//! One bounded setting in the per-profile auxiliary database. Only this daemon
//! touches it. The HTTP actor reads a committed copy without doing SQL at 4 Hz.
use super::{AutomationService, db_err, encode, full};
use liquid_protocol::{Appearance, Problem};
use rusqlite::{Connection, OptionalExtension};

pub(super) fn read(db: &Connection) -> Result<Appearance, Problem> {
    // Bound damaged input in SQLite before decoding. Recovery of transfers must
    // not depend on a decorative setting: invalid data restores confirmation.
    let saved: Option<Option<String>> = db
        .query_row(
            "SELECT CASE WHEN typeof(v) = 'text' AND length(CAST(v AS BLOB)) <= 128
                THEN v END FROM settings WHERE k = 'appearance.v1'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    Ok(saved
        .flatten()
        .and_then(|text| serde_json::from_str::<Appearance>(&text).ok())
        .filter(|a| a.revision != 0)
        .unwrap_or_default())
}

impl AutomationService {
    pub(crate) fn appearance(&self) -> Appearance {
        *self.appearance.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) async fn set_appearance(
        &self,
        expected_revision: u64,
        compact: bool,
        confirm_exit: bool,
    ) -> Result<Appearance, Problem> {
        let cache = self.appearance.clone();
        // op() opens a blocking connection with IMMEDIATE transactions, a
        // bounded busy timeout, and FULL synchronization. Publish in the same
        // worker even when the IPC receiver disconnects during the commit.
        self.op(move |db| {
            let tx = db.transaction().map_err(db_err)?;
            let current = read(&tx)?;
            if expected_revision != current.revision {
                return Err(Problem::new(
                    "revision_conflict",
                    "Otro cliente cambió las preferencias del perfil",
                    "Actualiza los ajustes antes de guardarlos de nuevo",
                ));
            }
            let next = Appearance {
                revision: current.revision.checked_add(1).ok_or_else(full)?,
                compact,
                confirm_exit,
            };
            tx.execute(
                "INSERT INTO settings(k,v) VALUES('appearance.v1',?1)
                 ON CONFLICT(k) DO UPDATE SET v=excluded.v",
                [encode(&next)?],
            )
            .map_err(db_err)?;
            tx.commit().map_err(db_err)?;
            // Consecutive writers may finish notification in reverse order.
            let mut saved = cache.lock().unwrap_or_else(|e| e.into_inner());
            if next.revision > saved.revision {
                *saved = next;
            }
            Ok(next)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{service::Service, store::Store};
    use liquid_protocol::{Command, Reply, Uuid};

    async fn observe(service: &Service) -> Appearance {
        let Reply::Snapshot(snapshot) = service.call(Command::List).await else {
            panic!("no snapshot");
        };
        assert_eq!(snapshot.catalog.total, 0);
        snapshot.appearance
    }

    #[tokio::test]
    async fn appearance_is_durable_profile_scoped_and_rejects_a_racing_edit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.sqlite");
        let (service, task) = Service::start(Store::open(&path).unwrap()).await.unwrap();
        assert_eq!(observe(&service).await, Appearance::default());
        let left = Uuid::new_v4();
        let right = Uuid::new_v4();
        let edit = |id, compact| Command::SetAppearance {
            request_id: id,
            expected_revision: 0,
            compact,
            confirm_exit: false,
        };
        let (a, b) = tokio::join!(
            service.call(edit(left, true)),
            service.call(edit(right, false))
        );
        let mut successes = 0;
        let mut saved = Appearance::default();
        for (id, compact, reply) in [(left, true, a), (right, false, b)] {
            match reply {
                Reply::Appearance {
                    request_id,
                    appearance,
                } => {
                    successes += 1;
                    assert_eq!(request_id, id);
                    assert_eq!(
                        appearance,
                        Appearance {
                            revision: 1,
                            compact,
                            confirm_exit: false
                        }
                    );
                    saved = appearance;
                }
                Reply::Error(problem) => assert_eq!(problem.code, "revision_conflict"),
                _ => panic!("unexpected response"),
            }
        }
        assert_eq!(successes, 1);
        assert_eq!(observe(&service).await, saved);
        assert!(matches!(
            service.call(Command::Shutdown).await,
            Reply::Accepted
        ));
        task.await.unwrap().unwrap();
        drop(service);
        let (restarted, task) = Service::start(Store::open(&path).unwrap()).await.unwrap();
        assert_eq!(observe(&restarted).await, saved);
        let second = tempfile::tempdir().unwrap();
        let (other, other_task) =
            Service::start(Store::open(&second.path().join("state.sqlite")).unwrap())
                .await
                .unwrap();
        assert_eq!(observe(&other).await, Appearance::default());
        for (instance, task) in [(restarted, task), (other, other_task)] {
            assert!(matches!(
                instance.call(Command::Shutdown).await,
                Reply::Accepted
            ));
            task.await.unwrap().unwrap();
        }
    }

    #[test]
    fn damaged_appearance_restores_close_confirmation_and_never_allocates_a_large_value() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE settings(k TEXT PRIMARY KEY,v TEXT NOT NULL)")
            .unwrap();
        assert_eq!(read(&db).unwrap(), Appearance::default());
        for raw in [
            "{",
            r#"{"revision":0,"compact":true,"confirm_exit":false}"#,
            &"x".repeat(1024),
        ] {
            db.execute(
                "INSERT OR REPLACE INTO settings VALUES('appearance.v1',?)",
                [raw],
            )
            .unwrap();
            assert_eq!(read(&db).unwrap(), Appearance::default());
        }
        let largest = Appearance {
            revision: u64::MAX,
            compact: false,
            confirm_exit: false,
        };
        db.execute(
            "INSERT OR REPLACE INTO settings VALUES('appearance.v1',?)",
            [encode(&largest).unwrap()],
        )
        .unwrap();
        assert_eq!(read(&db).unwrap(), largest);
    }
}
