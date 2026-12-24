use super::*;
use std::{fs, process::Command};
use tempfile::TempDir;

const NOTE: &[u8] = b"liquid archive fixture\n";
#[derive(Default)]
struct Effects(Mutex<Vec<(Uuid, Uuid, Delivery, bool)>>);
impl WorkflowEffects for Effects {
    fn deliver<'a>(
        &'a self,
        stage: Uuid,
        a: &'a PublishedArtifact,
        d: &'a Delivery,
        retry: bool,
    ) -> BoxFuture<'a, Result<DeliveryState, Problem>> {
        Box::pin(async move {
            self.0.lock().unwrap().push((stage, a.id, d.clone(), retry));
            Ok(DeliveryState::Finished {
                receipt: stage.to_string(),
            })
        })
    }
}
struct Fixture {
    root: TempDir,
    w: WorkflowService,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["profile", "source", "out"] {
            fs::create_dir(root.path().join(dir)).unwrap();
        }
        let w = WorkflowService::open(&root.path().join("profile")).unwrap();
        Self { root, w }
    }
    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }
    fn spec(&self) -> RuleSpec {
        RuleSpec {
            id: "local".into(),
            enabled: true,
            scope: Scope {
                origin: None,
                queue: None,
                directory: Some(self.path("source")),
                suffix: "*".into(),
            },
            extract: Some(Extraction {
                directory: self.path("out"),
                parts: 1,
                max_files: 8,
                max_bytes: 128 << 20,
            }),
            command: None,
            upload: None,
            notify: None,
        }
    }
    async fn configure(&self, s: RuleSpec) -> Rule {
        let WorkflowReply::Preview { review, .. } = self
            .w
            .call(WorkflowRequest::Preview {
                rule: Box::new(s),
                expected_revision: 0,
                sample: None,
            })
            .await
            .unwrap()
        else {
            panic!()
        };
        let WorkflowReply::Rule(r) = self.w.call(WorkflowRequest::Save { review }).await.unwrap()
        else {
            panic!()
        };
        r
    }
    fn archive(&self, name: &str, kind: &str) -> PublishedArtifact {
        let p = self.path(&format!("source/{name}"));
        let status = Command::new(python())
            .args(["-I", "-S", "-B", "-c", include_str!("fixtures.py")])
            .arg(&p)
            .arg(kind)
            .status()
            .unwrap();
        assert!(status.success());
        artifact(p)
    }
    async fn runs(&self) -> Vec<WorkflowRun> {
        let WorkflowReply::Runs { entries, .. } = self
            .w
            .call(WorkflowRequest::Runs { before: None })
            .await
            .unwrap()
        else {
            panic!()
        };
        entries
    }
    async fn run(&self) -> WorkflowRun {
        let mut runs = self.runs().await;
        assert_eq!(runs.len(), 1);
        runs.remove(0)
    }
    async fn tick(&self) {
        self.w.tick(&Effects::default()).await.unwrap();
    }
    fn reopen(&mut self) {
        self.w = WorkflowService::open(&self.path("profile")).unwrap();
    }
    async fn decide(&self, r: &WorkflowRun, d: Decision) -> Result<WorkflowReply, Problem> {
        self.w
            .call(WorkflowRequest::Decide {
                id: r.id,
                revision: r.revision,
                decision: d,
            })
            .await
    }
}
fn artifact(path: PathBuf) -> PublishedArtifact {
    PublishedArtifact {
        id: Uuid::new_v4(),
        published_ms: now(),
        sha256: hex(&Sha256::digest(fs::read(&path).unwrap())),
        path,
        origin: Some("https://fixture.invalid".into()),
        queue: None,
    }
}
fn python() -> PathBuf {
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("LIQUID_WINDOWS_PYTHON").expect("trusted Python"));
    #[cfg(not(windows))]
    Path::new("/usr/bin/python3").canonicalize().unwrap()
}

#[cfg(windows)]
#[test]
fn http_verbatim_prefix_matches_the_reviewed_folder_but_never_a_neighbour() {
    let folder = Path::new(r"C:\Downloads\A");
    assert!(same_directory(folder, Path::new(r"\\?\C:\Downloads\A")));
    assert!(!same_directory(folder, Path::new(r"\\?\D:\Downloads\A")));
    assert!(!same_directory(folder, Path::new(r"\\?\C:\Downloads\a")));
    assert!(!same_directory(
        folder,
        Path::new(r"\\?\C:\Downloads\A\other")
    ));
    assert!(same_directory(
        Path::new(r"\\server\share\a"),
        Path::new(r"\\?\UNC\server\share\a")
    ));
}

#[cfg(windows)]
#[test]
fn directory_commit_rejects_collisions_and_replaced_stages_without_an_auxiliary() {
    let fixture = Fixture::new();
    let options = fixture.spec().extract.unwrap();
    let dest = &options.directory;
    let run = Uuid::new_v4();
    let target = dest.join(publish::target(run));
    let mut publication = publish::prepare(dest).unwrap();
    let area = publication.open(dest, run).unwrap();
    fs::write(area.path.join("canción.txt"), NOTE).unwrap();
    publication.signature = Some(area.inventory(&options, &CancellationToken::new()).unwrap());
    fs::create_dir(&target).unwrap();
    fs::write(target.join("owner"), b"keep").unwrap();
    assert_eq!(
        publication.commit(dest, run, &area).unwrap_err().code,
        "extraction_collision"
    );
    assert_eq!(fs::read(target.join("owner")).unwrap(), b"keep");
    fs::rename(&area.path, dest.join("moved")).unwrap();
    fs::create_dir(&area.path).unwrap();
    fs::write(area.path.join("foreign"), b"keep").unwrap();
    assert!(publication.discard_staging(dest, run).is_err());
    assert!(area.clear().is_err());
    assert_eq!(fs::read(area.path.join("foreign")).unwrap(), b"keep");
}

#[cfg(windows)]
#[test]
fn implicit_shells_and_alternate_streams_are_never_reviewed_as_programs() {
    let fixture = Fixture::new();
    for name in [
        "source/on-done.cmd",
        "source/on-done.bat",
        "source/on-done.ps1",
    ] {
        let path = fixture.path(name);
        fs::write(&path, b"ignored").unwrap();
        assert!(execute::pin(&path).is_err());
    }
    assert!(!execute::safe_absolute(
        &fixture.path("source/normal.txt:hidden.exe")
    ));
}

#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python for the archive fixture")]
async fn review_does_not_run_delayed_publications_and_explicit_apply_deduplicates() {
    let f = Fixture::new();
    let sample = f.archive("item.tar", "tar");
    let mut s = f.spec();
    f.w.published(sample.clone()).await.unwrap();
    s.scope.origin = Some("https://unrelated.invalid".into());
    let WorkflowReply::Preview {
        matches, review, ..
    } =
        f.w.call(WorkflowRequest::Preview {
            rule: Box::new(s.clone()),
            expected_revision: 0,
            sample: Some(sample.id),
        })
        .await
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(matches, Some(false));
    assert!(f.runs().await.is_empty());
    s.scope.origin = sample.origin.clone();
    let r = f.configure(s).await;
    assert_eq!(
        f.w.call(WorkflowRequest::Save { review })
            .await
            .unwrap_err()
            .code,
        "workflow_conflict"
    );
    let mut old = sample.clone();
    old.id = Uuid::new_v4();
    old.published_ms = 1;
    f.w.published(old).await.unwrap();
    f.w.published(sample.clone()).await.unwrap();
    assert!(f.runs().await.is_empty());
    for _ in 0..2 {
        f.w.call(WorkflowRequest::Apply {
            rule: r.spec.id.clone(),
            expected_revision: r.revision,
            artifact: sample.id,
        })
        .await
        .unwrap();
    }
    assert_eq!(f.run().await.artifact, sample);
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn real_tar_zip_and_7z_publish_identical_bytes_and_replay_without_cascades() {
    for (name, kind) in [
        ("notes.tar.gz", "tar"),
        ("notes.zip", "zip"),
        ("notes.7z", "7z"),
    ] {
        let mut f = Fixture::new();
        f.configure(f.spec()).await;
        let a = f.archive(name, kind);
        let original = fs::read(&a.path).unwrap();
        f.w.published(a.clone()).await.unwrap();
        f.tick().await;
        let r = f.run().await;
        assert_eq!(r.state, RunState::Completed, "{kind} {:?}", r.result_code);
        assert_eq!(
            fs::read(r.extracted.unwrap().join("note.txt")).unwrap(),
            NOTE
        );
        f.reopen();
        f.w.published(a.clone()).await.unwrap();
        f.tick().await;
        assert_eq!(f.run().await.history.len(), 1);
        assert_eq!(fs::read(a.path).unwrap(), original);
        assert_eq!(fs::read_dir(f.path("out")).unwrap().count(), 1);
    }
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn incomplete_split_waits_across_restart_and_revalidates_secondary_parts() {
    for corrupt in [false, true] {
        let mut f = Fixture::new();
        let mut spec = f.spec();
        spec.scope.suffix = ".001".into();
        spec.extract.as_mut().unwrap().parts = 2;
        f.configure(spec).await;
        let zip = f.archive("notes.zip", "zip");
        let bytes = fs::read(zip.path).unwrap();
        let cut = bytes.len() / 2;
        let first = f.path("source/notes.zip.001");
        let second = f.path("source/notes.zip.002");
        fs::write(&first, &bytes[..cut]).unwrap();
        fs::write(&second, &bytes[cut..]).unwrap();
        f.w.published(artifact(first)).await.unwrap();
        f.tick().await;
        assert_eq!(f.run().await.state, RunState::WaitingParts);
        f.reopen();
        let part = artifact(second.clone());
        if corrupt {
            fs::write(second, b"replaced").unwrap();
        }
        f.w.published(part).await.unwrap();
        f.tick().await;
        let r = f.run().await;
        if corrupt {
            assert_eq!(r.result_code.as_deref(), Some("workflow_identity"));
        } else {
            assert_eq!(r.state, RunState::Completed);
            assert_eq!(
                fs::read(r.extracted.unwrap().join("note.txt")).unwrap(),
                NOTE
            );
        }
    }
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn password_is_one_use_redacted_and_requested_again_after_restart() {
    let mut f = Fixture::new();
    f.configure(f.spec()).await;
    let a = f.archive("encrypted.zip", "password");
    f.w.published(a).await.unwrap();
    f.tick().await;
    for (pw, reopen, expected) in [
        ("wrong", false, RunState::NeedsPassword),
        ("fixture-only", true, RunState::NeedsPassword),
        ("fixture-only", false, RunState::Completed),
    ] {
        let r = f.run().await;
        assert_eq!(r.state, RunState::NeedsPassword);
        let request = WorkflowRequest::Password {
            id: r.id,
            revision: r.revision,
            password: SecretToken::new(pw.into()),
        };
        assert!(!format!("{request:?}").contains(pw));
        f.w.call(request).await.unwrap();
        if reopen {
            f.reopen();
        }
        f.tick().await;
        assert_eq!(f.run().await.state, expected);
    }
    assert_eq!(
        fs::read(f.run().await.extracted.unwrap().join("note.txt")).unwrap(),
        NOTE
    );
    for e in fs::read_dir(f.path("profile")).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_file() {
            assert!(
                !fs::read(e.path())
                    .unwrap()
                    .windows(12)
                    .any(|w| w == b"fixture-only")
            );
        }
    }
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn unsafe_members_expansion_and_entry_budget_preserve_source_and_leave_no_partial_output() {
    for (kind, code) in [
        ("parent", "archive_invalid"),
        ("device", "archive_invalid"),
        ("stream", "archive_invalid"),
        ("symlink", "archive_invalid"),
        ("hardlink", "archive_invalid"),
        ("ratio", "workflow_limit"),
        ("entries", "workflow_limit"),
    ] {
        let f = Fixture::new();
        let mut s = f.spec();
        if kind == "entries" {
            s.extract.as_mut().unwrap().max_files = 1;
        }
        f.configure(s).await;
        let a = f.archive("notes.tar.gz", kind);
        f.w.published(a.clone()).await.unwrap();
        f.tick().await;
        let r = f.run().await;
        assert_eq!(r.state, RunState::Failed);
        assert_eq!(r.result_code.as_deref(), Some(code), "{kind}");
        assert!(r.extracted.is_none());
        assert_eq!(artifact(a.path).sha256, a.sha256);
        assert!(!f.path("out/outside.txt").exists());
        assert!(!f.path("outside.txt").exists());
        for e in fs::read_dir(f.path("out")).unwrap() {
            assert_eq!(fs::read_dir(e.unwrap().path()).unwrap().count(), 0);
        }
        f.decide(&r, Decision::Abort).await.unwrap();
        assert_eq!(fs::read_dir(f.path("out")).unwrap().count(), 0);
    }
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python")]
async fn process_timeout_requires_decision_and_deliveries_follow_order() {
    let mut f = Fixture::new();
    let mut s = f.spec();
    s.extract = None;
    let counter = f.path("receipt.txt");
    let effects = Effects::default();
    let arg = "a name; spaces & wildcard *";
    let root = f.path("source/input.txt");
    fs::write(&root, NOTE).unwrap();
    s.command=Some(PostCommand{program:python(),args:vec!["-I".into(),"-S".into(),"-B".into(),"-c".into(),"import pathlib,sys,time; p=pathlib.Path(sys.argv[1]); p.write_bytes(p.read_bytes()+b'!' if p.exists() else (pathlib.Path(sys.argv[2]).read_bytes()+sys.argv[3].encode())); time.sleep(5)".into(),counter.display().to_string(),"{file}".into(),arg.into()],timeout_seconds:1});
    s.upload = Some(Delivery::Upload {
        destination: Uuid::new_v4(),
        key: "original.txt".into(),
    });
    s.notify = Some(Delivery::Webhook {
        endpoint: Uuid::new_v4(),
    });
    f.configure(s).await;
    let a = artifact(root);
    f.w.published(a.clone()).await.unwrap();
    f.w.tick(&effects).await.unwrap();
    let r = f.run().await;
    let expected = [NOTE, arg.as_bytes()].concat();
    assert_eq!(fs::read(&counter).unwrap(), expected);
    assert_eq!(r.state, RunState::OutcomeUnknown);
    assert!(effects.0.lock().unwrap().is_empty());
    f.reopen();
    f.w.published(a.clone()).await.unwrap();
    f.tick().await;
    assert_eq!(fs::read(&counter).unwrap(), expected);
    assert_eq!(f.run().await, r);
    f.decide(&r, Decision::AcceptUnknown).await.unwrap();
    assert_eq!(
        f.decide(&r, Decision::Retry).await.unwrap_err().code,
        "workflow_conflict"
    );
    f.w.tick(&effects).await.unwrap();
    f.w.tick(&effects).await.unwrap();
    f.w.tick(&effects).await.unwrap();
    let done = f.run().await;
    assert_eq!(done.state, RunState::Completed);
    assert_eq!(
        done.history.iter().map(|s| s.phase).collect::<Vec<_>>(),
        vec![Phase::Command, Phase::Upload, Phase::Notify]
    );
    let receipts = effects.0.lock().unwrap();
    assert_eq!(receipts.len(), 2);
    assert_ne!(receipts[0].0, receipts[1].0);
    assert!(receipts.iter().all(|r| r.1 == a.id && !r.3));
    assert_eq!(fs::read(a.path).unwrap(), NOTE);
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python")]
async fn crash_after_effect_before_receipt_never_repeats_command_and_reclaims_its_scratch() {
    let mut f = Fixture::new();
    let mut s = f.spec();
    let marker = f.path("receipt.txt");
    s.extract = None;
    s.command = Some(PostCommand {
        program: python(),
        args: vec![
            "-I".into(),
            "-S".into(),
            "-B".into(),
            "-c".into(),
            "import sys; open(sys.argv[1],'ab').write(b'once')".into(),
            marker.display().to_string(),
        ],
        timeout_seconds: 5,
    });
    f.configure(s).await;
    let a = f.archive("notes.zip", "zip");
    f.w.published(a).await.unwrap();
    let mut r = f.w.db.tx(store::next).await.unwrap().unwrap();
    assert!(matches!(
        f.w.step(&mut r, &Effects::default()).await.unwrap(),
        Progress::Done(_)
    ));
    let scratch = f.w.db.scratch(&f.path("profile")).unwrap().keep();
    fs::write(scratch.join("artifact"), NOTE).unwrap();
    f.reopen();
    f.tick().await;
    assert_eq!(f.run().await.state, RunState::OutcomeUnknown);
    assert_eq!(fs::read(marker).unwrap(), b"once");
    assert!(!scratch.exists());
}
#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn crash_after_directory_publication_before_receipt_validates_tree_and_reuses_it() {
    for tamper in [false, true] {
        let mut f = Fixture::new();
        f.configure(f.spec()).await;
        let a = f.archive("notes.zip", "zip");
        f.w.published(a).await.unwrap();
        let mut r = f.w.db.tx(store::next).await.unwrap().unwrap();
        assert!(matches!(
            f.w.step(&mut r, &Effects::default()).await.unwrap(),
            Progress::Done(_)
        ));
        let out = r.run.extracted.unwrap();
        if tamper {
            fs::write(out.join("note.txt"), b"foreign").unwrap();
        }
        f.reopen();
        f.tick().await;
        let final_run = f.run().await;
        if tamper {
            assert_eq!(final_run.result_code.as_deref(), Some("workflow_identity"));
            assert_eq!(fs::read(out.join("note.txt")).unwrap(), b"foreign");
        } else {
            assert_eq!(final_run.state, RunState::Completed);
            assert_eq!(fs::read(out.join("note.txt")).unwrap(), NOTE);
        }
        assert_eq!(fs::read_dir(f.path("out")).unwrap().count(), 1);
    }
}

#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn pruning_keeps_unfinished_work_and_suppresses_replayed_old_publications() {
    let mut f = Fixture::new();
    let mut spec = f.spec();
    spec.scope.suffix = ".001".into();
    spec.extract.as_mut().unwrap().parts = 2;
    f.configure(spec).await;
    let a = f.archive("early.zip", "zip");
    let data = fs::read(&a.path).unwrap();
    let cut = data.len() / 2;
    let one = f.path("source/bundle.zip.001");
    let two = f.path("source/bundle.zip.002");
    fs::write(&one, &data[..cut]).unwrap();
    fs::write(&two, &data[cut..]).unwrap();
    let one = artifact(one);
    let two = artifact(two);
    f.w.published(one.clone()).await.unwrap();
    f.w.published(a.clone()).await.unwrap();
    f.tick().await;
    let WorkflowReply::Pruned {
        artifacts, runs, ..
    } =
        f.w.call(WorkflowRequest::Prune { keep_days: 0 })
            .await
            .unwrap()
    else {
        panic!()
    };
    assert_eq!((artifacts, runs), (1, 0));
    f.reopen();
    f.w.published(two.clone()).await.unwrap();
    f.tick().await;
    assert_eq!(f.run().await.state, RunState::Completed);
    f.w.call(WorkflowRequest::Prune { keep_days: 0 })
        .await
        .unwrap();
    f.w.published(one).await.unwrap();
    f.w.published(two).await.unwrap();
    f.w.published(a).await.unwrap();
    assert!(f.runs().await.is_empty());
}

#[tokio::test]
#[cfg_attr(windows, ignore = "requires pinned Python and Windows libarchive")]
async fn replacement_of_reviewed_program_or_published_extraction_blocks_command() {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    for replace_program in [true, false] {
        let f = Fixture::new();
        let mut spec = f.spec();
        let program = f.path("reviewed.exe");
        let marker = f.path("effect");
        #[cfg(unix)]
        {
            fs::write(&program, b"#!/bin/sh\nprintf done > \"$1\"\n").unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        }
        #[cfg(windows)]
        fs::copy(python(), &program).unwrap();
        spec.command = Some(PostCommand {
            program: program.clone(),
            args: vec![marker.display().to_string(), "{extracted}".into()],
            timeout_seconds: 5,
        });
        f.configure(spec).await;
        let a = f.archive("notes.tar", "tar");
        f.w.published(a.clone()).await.unwrap();
        f.tick().await;
        let r = f.run().await;
        assert_eq!(r.stage, Some(Phase::Command));
        if replace_program {
            fs::write(program, b"#!/bin/sh\nexit 0\n").unwrap();
        } else {
            fs::write(r.extracted.unwrap().join("note.txt"), b"unreviewed").unwrap();
        }
        f.tick().await;
        assert_eq!(
            f.run().await.result_code.as_deref(),
            Some("workflow_identity")
        );
        assert!(!marker.exists());
        assert_eq!(artifact(a.path).sha256, a.sha256);
    }
}

#[tokio::test]
async fn all_backend_roots_have_stable_pages_and_selected_rule_matches() {
    let f = Fixture::new();
    let mut spec = f.spec();
    spec.scope.suffix = ".zip".into();
    let rule = f.configure(spec).await;
    let mut ids = Vec::new();
    for n in 0..34 {
        let path = f.path(&format!(
            "source/{n}.{}",
            if n % 2 == 0 { "zip" } else { "tar" }
        ));
        fs::write(&path, NOTE).unwrap();
        let a = artifact(path);
        ids.push(a.id);
        f.w.published(a).await.unwrap();
    }
    let request = |before| WorkflowRequest::Artifacts {
        before,
        rule: Some(rule.spec.id.clone()),
    };
    let WorkflowReply::Artifacts {
        entries,
        before: Some(next),
        rule: Some(view),
    } = f.w.call(request(None)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(view, rule);
    assert_eq!(entries.len(), 32);
    assert_eq!(entries[0].artifact.id, ids[33]);
    assert_eq!(entries[0].matches_rule, Some(false));
    assert_eq!(entries[1].matches_rule, Some(true));
    let WorkflowReply::Artifacts {
        entries,
        before: None,
        ..
    } = f.w.call(request(Some(next))).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1].artifact.id, ids[0]);
}
