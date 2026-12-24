use super::*;
use std::fs;
use tempfile::tempdir;

async fn fixture(catalog: &Store, out: &Path) -> Record {
    let id = Uuid::new_v4();
    let mut r = catalog.add(id, "magnet:?fixture".into()).await.unwrap();
    let snapshot = "0".repeat(64);
    r.job.metadata = Some(Metadata {
        v1: Some("1".repeat(40)),
        v2: None,
        snapshot: snapshot.clone(),
        private: false,
        trackers: 0,
        files: vec![
            TorrentFile {
                index: 0,
                path: "a/safe".into(),
                bytes: 4,
            },
            TorrentFile {
                index: 1,
                path: "a/unselected".into(),
                bytes: 5,
            },
        ],
    });
    r.job.selection = Some(Selection {
        snapshot,
        files: vec![0],
        output: out.to_owned(),
        peers: vec![],
        max_peers: 2,
        download_bps: 4096,
        upload_bps: 1024,
        seed_seconds: 0,
        seed_ratio_percent: 100,
    });
    let dir = disk::stage(&catalog.0, &r).unwrap().join("payload/a");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("safe"), b"data").unwrap();
    fs::write(dir.join("unselected"), b"extra").unwrap();
    r.job.summary.state = TorrentState::Downloading;
    catalog.update(&r).await.unwrap();
    r
}

#[tokio::test]
async fn publication_replays_without_clobber_and_recovery_requires_explicit_resume() {
    let profile = tempdir().unwrap();
    let output = tempdir().unwrap();
    let destination = output.path().join("files");
    let catalog = Store::open(profile.path()).unwrap();
    let r = fixture(&catalog, &destination).await;
    let stage = disk::stage(&catalog.0, &r).unwrap();
    let cancel = CancellationToken::new();
    disk::finish(&r, &stage, false, &cancel).unwrap();
    disk::finish(&r, &stage, false, &cancel).unwrap();
    assert_eq!(fs::read(destination.join("a/safe")).unwrap(), b"data");
    assert!(!destination.join("a/unselected").exists());
    fs::write(destination.join("a/safe"), b"edit").unwrap();
    assert_eq!(
        disk::finish(&r, &stage, true, &cancel).unwrap_err().code,
        "torrent_recheck_failed"
    );
    let catalog = Store::open(profile.path()).unwrap();
    assert_eq!(
        catalog
            .get(r.job.summary.id)
            .await
            .unwrap()
            .unwrap()
            .job
            .summary
            .state,
        TorrentState::Paused
    );
    catalog.retire(r.job.summary.id).await.unwrap();
    catalog.retire(r.job.summary.id).await.unwrap();
    assert!(!stage.exists());
    assert_eq!(fs::read(destination.join("a/safe")).unwrap(), b"edit");
    assert!(
        catalog
            .add(r.job.summary.id, "magnet:?fixture".into())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn foreign_output_and_replaced_stage_survive_cleanup() {
    let profile = tempdir().unwrap();
    let output = tempdir().unwrap();
    let dest = output.path().join("already");
    let catalog = Store::open(profile.path()).unwrap();
    let mut r = fixture(&catalog, &dest).await;
    fs::create_dir(&dest).unwrap();
    fs::write(dest.join("owner"), b"untouched").unwrap();
    let stage = disk::stage(&catalog.0, &r).unwrap();
    assert_eq!(
        disk::finish(&r, &stage, false, &CancellationToken::new())
            .unwrap_err()
            .code,
        "torrent_destination"
    );
    r.job.summary.state = TorrentState::Paused;
    catalog.update(&r).await.unwrap();
    fs::rename(&stage, profile.path().join("original-stage")).unwrap();
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join("foreign"), b"keep").unwrap();
    assert_eq!(
        catalog.retire(r.job.summary.id).await.unwrap_err().code,
        "torrent_stage_changed"
    );
    assert_eq!(fs::read(stage.join("foreign")).unwrap(), b"keep");
    assert_eq!(fs::read(dest.join("owner")).unwrap(), b"untouched");
}

#[tokio::test]
async fn selected_file_outbox_commits_with_availability_and_stays_acknowledged() {
    let profile = tempdir().unwrap();
    let output = tempdir().unwrap();
    let store = Store::open(profile.path()).unwrap();
    let dest = output.path().join("published");
    let mut row = fixture(&store, &dest).await;
    let stage = disk::stage(&store.0, &row).unwrap();
    let files = disk::finish(&row, &stage, false, &CancellationToken::new()).unwrap();
    row.job.summary.available = true;
    row.job.summary.state = TorrentState::Completed;
    let expected_id = files[0].id.to_string();
    let published = store.publish(row, files).await.unwrap();
    let expected_path = dest.join("a").join("safe").to_str().unwrap().to_owned();
    store
        .op(move |db| {
            let (id, path, size): (String, String, u64) = db
                .query_row("SELECT id,path,bytes FROM published_outbox", [], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as u64))
                })
                .unwrap();
            assert_eq!(id, expected_id);
            assert_eq!(path, expected_path);
            assert_eq!(size, 4);
            db.execute("DELETE FROM published_outbox", []).unwrap();
            Ok(())
        })
        .await
        .unwrap();
    let replay = disk::finish(&published, &stage, false, &CancellationToken::new()).unwrap();
    store.publish(published, replay).await.unwrap();
    store
        .op(|db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM published_outbox", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
            Ok(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn publication_rejects_replacement_of_the_reviewed_destination_parent() {
    let profile = tempdir().unwrap();
    let output = tempdir().unwrap();
    let parent = output.path().join("chosen");
    fs::create_dir(&parent).unwrap();
    let catalog = Store::open(profile.path()).unwrap();
    let mut row = fixture(&catalog, &parent.join("files")).await;
    row.output_parent = Some(disk::identity(&parent).unwrap());
    fs::rename(&parent, output.path().join("moved")).unwrap();
    fs::create_dir(&parent).unwrap();
    let stage = disk::stage(&catalog.0, &row).unwrap();
    assert_eq!(
        disk::finish(&row, &stage, false, &CancellationToken::new())
            .unwrap_err()
            .code,
        "torrent_destination"
    );
    assert!(!parent.join("files").exists());
}

#[tokio::test]
async fn resume_retains_the_audit_or_the_original_seed_window_and_debit() {
    let profile = tempdir().unwrap();
    let output = tempdir().unwrap();
    let catalog = Store::open(profile.path()).unwrap();
    let mut r = fixture(&catalog, &output.path().join("files")).await;
    let id = r.job.summary.id;
    r.job.summary.available = true;
    r.job.summary.received = 4;
    r.job.summary.wanted = 4;
    r.published_events = true;
    r.job.selection.as_mut().unwrap().seed_seconds = 60;
    r.seed_until = Some(160);
    r.seed_debit = Some(1);
    r.job.summary.state = TorrentState::Seeding;
    catalog.update(&r).await.unwrap();

    let catalog = Store::open(profile.path()).unwrap();
    let mut r = catalog.get(id).await.unwrap().unwrap();
    assert_eq!(r.job.summary.state, TorrentState::Paused);
    assert_eq!(r.next_phase(150), TorrentState::Seeding);
    assert_eq!(r.seed_allowance(150), Some((160, 1, 3)));
    assert_eq!(r.next_phase(160), TorrentState::Completed);
    assert_eq!(r.next_phase(100), TorrentState::Seeding);
    assert_eq!(r.next_phase(99), TorrentState::Completed); // Clock rolled back.
    r.seed_debit = Some(4);
    assert_eq!(r.next_phase(150), TorrentState::Completed);
    r.seed_debit = None; // A pre-meter catalog cannot grant another full quota.
    assert_eq!(r.next_phase(150), TorrentState::Completed);
    r.seed_debit = Some(1);
    r.job.summary.state = TorrentState::Checking;
    catalog.update(&r).await.unwrap();
    let catalog = Store::open(profile.path()).unwrap();
    let mut r = catalog.get(id).await.unwrap().unwrap();
    assert_eq!(r.next_phase(150), TorrentState::Checking);
    assert_eq!(r.next_phase(170), TorrentState::Checking);
    r.job.summary.available = false;
    assert_eq!(r.next_phase(150), TorrentState::Checking);

    // A failed sidecar recheck of a published seed must not trigger another
    // download or another publication on Resume.
    r.resume_phase = Some(TorrentState::Seeding);
    assert_eq!(r.next_phase(150), TorrentState::Checking);
    r.published_events = false;
    r.resume_phase = None;
    assert_eq!(r.next_phase(150), TorrentState::Downloading);
    r.job.metadata = None;
    assert_eq!(r.next_phase(150), TorrentState::Resolving);
}

#[tokio::test]
async fn pause_barrier_propagates_a_failed_catalog_write() {
    let (sender, receiver) = watch::channel(None);
    sender.send(Some(Err(storage()))).unwrap();
    assert_eq!(wait_for_save(receiver).await.unwrap_err(), storage());
    let (sender, receiver) = watch::channel(None);
    drop(sender);
    assert!(wait_for_save(receiver).await.is_err());
}
