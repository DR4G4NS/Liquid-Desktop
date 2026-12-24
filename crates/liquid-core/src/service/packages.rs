use super::*;
use liquid_protocol::packages::{self, JobOriginDetail, PackageDetail, PackageRow};

impl Actor {
    pub(super) async fn package_command(&mut self, c: Command) -> Result<Reply, Problem> {
        packages::validate_command(&c)?;
        let (id, rev, req, edit) = match c {
            Command::InspectPackages {
                request_id,
                id,
                expected_revision,
            } => (id, expected_revision, request_id, None),
            Command::EditPackages {
                request_id,
                id,
                expected_revision,
                edit,
            } => (id, expected_revision, request_id, Some(edit)),
            Command::InspectBatchOrigin { request_id, id } => {
                let record = self.selected_record(id, None).await?;
                return Ok(Reply::BatchOrigin(JobOriginDetail {
                    request_id,
                    id,
                    origin: record.batch_origin,
                }));
            }
            _ => return Err(invalid_state()),
        };
        if let Some(edit) = edit {
            let saved = self.store.edit_batch_packages(id, rev, edit).await?;
            self.install_batch(saved);
        } else if self.batch_ref(id)?.revision != rev {
            return Err(batch::revision_conflict());
        }
        let stored = self.batch_ref(id)?;
        let rows = stored
            .entries
            .iter()
            .map(|e| {
                let accepted = e.job_id.is_some();
                let (package, legacy) = if accepted {
                    match stored.accepted_packages.get(&e.id) {
                        Some(p) => (p.clone(), false),
                        None => (None, true),
                    }
                } else {
                    let p = stored
                        .assignments
                        .get(&e.id)
                        .map(|id| {
                            stored
                                .packages
                                .iter()
                                .find(|p| p.id == *id)
                                .cloned()
                                .ok_or_else(disk_problem)
                        })
                        .transpose()?;
                    (p, false)
                };
                Ok(PackageRow {
                    entry_id: e.id,
                    package,
                    accepted,
                    legacy,
                })
            })
            .collect::<Result<Vec<_>, Problem>>()?;
        Ok(Reply::Packages(PackageDetail {
            request_id: req,
            batch_id: id,
            revision: stored.revision,
            packages: stored.packages.clone(),
            rows,
        }))
    }
}
