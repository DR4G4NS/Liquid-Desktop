//! Configuration commands run on the same actor as jobs; disk validation stays
//! on a bounded blocking task and only committed values enter the live catalog.
use super::*;
use liquid_protocol::{
    batch::BatchPlacement,
    options::{
        JobOptionsPatch, OptionsPreview, Override, PolicyOverrides, ResolvedOptions,
        TransferOverrides, TransferProfile,
    },
};

pub(super) fn queue_fingerprints(
    config: &QueueConfig,
) -> Result<(String, Option<String>), Problem> {
    config.validate()?;
    let encode = |config: &QueueConfig, namespace: &str| -> Result<String, Problem> {
        Ok(format!(
            "{namespace}:{}",
            hex_digest(&serde_json::to_vec(config).map_err(|_| invalid_state())?)
        ))
    };
    // Old Create receipts are literal hashes over the original JSON. None is
    // omitted on the wire. An alias for a capped request must keep its cap.
    let (whole_ns, fields_ns) = if config.aggregate_bytes_per_second.is_some() {
        ("queue-cap-v1", "queue-cap-fields-v1")
    } else {
        ("queue-v1", "queue-fields-v1")
    };
    if config.profile.is_none() && config.overrides.is_empty() {
        return Ok((encode(config, whole_ns)?, None));
    }
    let primary = encode(config, fields_ns)?;
    if config.profile.is_some() {
        return Ok((primary, None));
    }
    let mut legacy = config.clone();
    if !config.overrides.policy.is_empty() {
        let Some(policy) = crate::options::legacy_policy(&config.overrides.policy) else {
            return Ok((primary, None));
        };
        legacy.policy = policy;
    }
    match &config.overrides.directory {
        Override::Inherit => (),
        Override::Set(Some(directory)) => legacy.directory = Some(directory.clone()),
        Override::Set(None) => return Ok((primary, None)),
    }
    legacy.overrides = Default::default();
    Ok((primary, Some(encode(&legacy, whole_ns)?)))
}

pub(super) fn prepare_overrides(
    mut fields: TransferOverrides,
) -> Result<TransferOverrides, Problem> {
    fields.validate()?;
    if let Override::Set(Some(directory)) = &fields.directory {
        let probe = normalize_destination(directory.join(".liquid-options-validation"))?;
        fields.directory = Override::Set(Some(
            probe
                .parent()
                .ok_or_else(invalid_destination)?
                .to_path_buf(),
        ));
    }
    Ok(fields)
}

impl Actor {
    pub(super) fn batch_resolved(
        &self,
        batch: &StoredBatch,
        queue: &Queue,
        patch: &liquid_protocol::options::PolicyPatch,
    ) -> Result<ResolvedOptions, Problem> {
        let mut base =
            self.options
                .resolve(queue, &PolicyOverrides::default(), OptionOrigin::Explicit)?;
        let current = batch.placement.clone().unwrap_or(BatchPlacement {
            queue_id: queue.id,
            queue_revision: queue.revision,
            priority: Default::default(),
            policy: TransferPolicy::default(),
            policy_origin: OptionOrigin::Explicit,
            policy_origins: None,
            configuration_stamp: None,
        });
        let (policy, origins) = crate::options::patch_policy(
            &current.policy,
            current.policy_origins.as_ref(),
            current.policy_origin,
            &base,
            patch,
            OptionOrigin::Batch {
                id: batch.id,
                revision: batch.revision.checked_add(1).ok_or_else(invalid_state)?,
            },
        )?;
        base.policy = policy;
        base.origins = origins;
        Ok(base)
    }

    async fn prepare_job_options(
        &self,
        id: Uuid,
        revision: u64,
        patch: JobOptionsPatch,
    ) -> Result<(StoredJob, ResolvedOptions), Problem> {
        let mut record = self.selected_record(id, Some(revision)).await?;
        if self.active.contains_key(&id)
            || !matches!(
                record.job.state,
                JobState::Held
                    | JobState::Queued
                    | JobState::Paused
                    | JobState::Interrupted
                    | JobState::Failed
            )
        {
            return Err(Problem::new(
                "job_options_busy",
                "Las opciones requieren un trabajo detenido",
                "Pausa y espera su barrera de escritura antes de editar",
            ));
        }
        let queue = self
            .queues
            .iter()
            .find(|q| q.id == record.job.placement.queue_id)
            .ok_or_else(crate::queues::missing)?;
        let mut resolved =
            self.options
                .resolve(queue, &PolicyOverrides::default(), OptionOrigin::Explicit)?;
        let (policy, origins) = crate::options::patch_policy(
            &record.job.policy,
            record.job.placement.policy_origins.as_ref(),
            record.job.placement.policy_origin,
            &resolved,
            &patch.policy,
            OptionOrigin::Explicit,
        )?;
        resolved.policy = policy.clone();
        resolved.origins = origins.clone();
        record.job.policy = policy;
        record.job.placement.policy_origin = origins.summary();
        record.job.placement.policy_origins = Some(origins);
        if let Some(requested) = patch.directory {
            if record.job.generation != 0
                || record.checkpoint.is_some()
                || record.publication.is_some()
                || record.job.durable_bytes != 0
            {
                return Err(Problem::new(
                    "destination_already_started",
                    "El destino ya pertenece a una transferencia iniciada",
                    "Conserva la carpeta; crea otra intención para descargar en otro destino",
                ));
            }
            let (destination, origin) = crate::queues::destination(&requested, &resolved)?;
            let destination =
                tokio::task::spawn_blocking(move || normalize_destination(destination))
                    .await
                    .map_err(|_| disk_problem())??;
            record.job.name = destination
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(invalid_destination)?
                .to_owned();
            record.temporary =
                destination.with_file_name(format!(".liquid-{}-1.part", record.job.id));
            record.job.destination = destination;
            record.job.placement.directory_origin = origin;
        }
        resolved.directory = record.job.destination.parent().map(Path::to_path_buf);
        resolved.directory_origin = record.job.placement.directory_origin;
        Ok((record, resolved))
    }

    pub(super) async fn transfer_command(&mut self, command: Command) -> Result<Reply, Problem> {
        match command {
            Command::CreateTransferProfile {
                config,
                idempotency_key,
            } => {
                let fingerprint = format!(
                    "transfer-profile-v1:{}",
                    hex_digest(&serde_json::to_vec(&config).map_err(|_| invalid_state())?)
                );
                if let Some(profile) = self
                    .store
                    .profile_by_create_key(idempotency_key, fingerprint.clone())
                    .await?
                {
                    return Ok(Reply::TransferProfile(profile));
                }
                let config = tokio::task::spawn_blocking(move || {
                    config.validate()?;
                    Ok::<_, Problem>(liquid_protocol::options::TransferProfileConfig {
                        name: config.name,
                        overrides: prepare_overrides(config.overrides)?,
                    })
                })
                .await
                .map_err(|_| disk_problem())??;
                let saved = self
                    .store
                    .create_transfer_profile(
                        TransferProfile {
                            id: Uuid::new_v4(),
                            revision: 1,
                            config,
                        },
                        idempotency_key,
                        fingerprint,
                    )
                    .await?;
                self.options.profiles.push(saved.clone());
                Ok(Reply::TransferProfile(saved))
            }
            Command::PatchTransferProfile {
                id,
                expected_revision,
                config,
            } => {
                let config = tokio::task::spawn_blocking(move || {
                    config.validate()?;
                    Ok::<_, Problem>(liquid_protocol::options::TransferProfileConfig {
                        name: config.name,
                        overrides: prepare_overrides(config.overrides)?,
                    })
                })
                .await
                .map_err(|_| disk_problem())??;
                let saved = self
                    .store
                    .save_transfer_profile(
                        TransferProfile {
                            id,
                            revision: expected_revision.checked_add(1).ok_or_else(invalid_state)?,
                            config,
                        },
                        expected_revision,
                    )
                    .await?;
                if let Some(old) = self.options.profiles.iter_mut().find(|p| p.id == id) {
                    *old = saved.clone();
                }
                Ok(Reply::TransferProfile(saved))
            }
            Command::RemoveTransferProfile {
                id,
                expected_revision,
            } => {
                self.store
                    .remove_transfer_profile(id, expected_revision)
                    .await?;
                self.options.profiles.retain(|profile| profile.id != id);
                Ok(Reply::TransferProfileRemoved { id })
            }
            Command::SetTransferDefaults {
                defaults,
                expected_revision,
            } => {
                let mut defaults = tokio::task::spawn_blocking(move || {
                    defaults.validate()?;
                    let fields = prepare_overrides(TransferOverrides {
                        directory: Override::Set(defaults.directory.clone()),
                        ..Default::default()
                    })?;
                    let mut defaults = defaults;
                    if let Override::Set(directory) = fields.directory {
                        defaults.directory = directory;
                    }
                    Ok::<_, Problem>(defaults)
                })
                .await
                .map_err(|_| disk_problem())??;
                defaults = self
                    .store
                    .set_transfer_defaults(defaults, expected_revision)
                    .await?;
                self.options.defaults = defaults.clone();
                Ok(Reply::TransferDefaults(defaults))
            }
            Command::PreviewOptions {
                request_id,
                selection,
                fields,
            } => {
                let queue = self.selected_queue(selection.queue_id, selection.expected_revision)?;
                let resolved = self
                    .options
                    .resolve(&queue, &fields, OptionOrigin::Explicit)?;
                Ok(Reply::Options(OptionsPreview {
                    request_id,
                    job_id: None,
                    job_revision: None,
                    batch_id: None,
                    batch_revision: None,
                    resolved,
                    destination: None,
                }))
            }
            Command::PreviewJobOptions {
                request_id,
                id,
                expected_revision,
                patch,
            } => {
                let (record, resolved) = self
                    .prepare_job_options(id, expected_revision, patch)
                    .await?;
                Ok(Reply::Options(OptionsPreview {
                    request_id,
                    job_id: Some(id),
                    job_revision: Some(expected_revision),
                    batch_id: None,
                    batch_revision: None,
                    resolved,
                    destination: Some(record.job.destination),
                }))
            }
            Command::ApplyJobOptions {
                id,
                expected_revision,
                patch,
                stamp,
            } => {
                let (mut record, resolved) = self
                    .prepare_job_options(id, expected_revision, patch)
                    .await?;
                if stamp != resolved.stamp {
                    return Err(crate::options::stale());
                }
                record.job.revision = record
                    .job
                    .revision
                    .checked_add(1)
                    .ok_or_else(invalid_state)?;
                self.save(record).await?;
                Ok(Reply::Job(self.selected_record(id, None).await?.job))
            }
            Command::PreviewBatchOptions {
                request_id,
                id,
                expected_revision,
                selection,
                patch,
                inherit_directory,
            } => {
                let batch = self.selected_batch(id)?;
                if batch.revision != expected_revision {
                    return Err(batch::revision_conflict());
                }
                let queue = self.selected_queue(selection.queue_id, selection.expected_revision)?;
                let mut resolved = self.batch_resolved(&batch, &queue, &patch)?;
                if !inherit_directory {
                    resolved.directory = Some(batch.directory);
                    resolved.directory_origin = batch.directory_origin;
                }
                if inherit_directory && resolved.directory.is_none() {
                    return Err(Problem::new(
                        "queue_directory_missing",
                        "La configuración heredada no tiene carpeta",
                        "Configura una carpeta o conserva los destinos del lote",
                    ));
                }
                Ok(Reply::Options(OptionsPreview {
                    request_id,
                    job_id: None,
                    job_revision: None,
                    batch_id: Some(id),
                    batch_revision: Some(expected_revision),
                    resolved,
                    destination: None,
                }))
            }
            _ => Err(invalid_state()),
        }
    }
}

#[cfg(test)]
mod queue_cap_fingerprints {
    use super::*;

    #[test]
    fn legacy_digests_remain_literal_and_capped_aliases_cannot_replay_uncapped_intentions() {
        // References are SHA-256 over the schema22 request JSON, not derived
        // from the queue_fingerprints implementation under test.
        let mut config = Queue::general().config;
        let historical_whole =
            "queue-v1:77c543708f257fb7a3a2b42a0313a2d1f162d3ff297361f7db89353c0f925fa9";
        let historical_default =
            "queue-v1:f8356da8e3a2f4a1119563a6524f6fcbc37e85690348e9ccdea5ad9303ccc371";
        let historical_fields =
            "queue-fields-v1:9ccf3deab1f8735fcb0c74cabdf8aae52a6b07ee1bd3d7b36bdf59af676e2ee2";
        assert_eq!(
            queue_fingerprints(&config).unwrap(),
            (historical_whole.into(), None)
        );
        config.overrides.policy = PolicyOverrides::from_policy(&TransferPolicy::default());
        assert_eq!(
            queue_fingerprints(&config).unwrap(),
            (historical_fields.into(), Some(historical_default.into()))
        );
        config.aggregate_bytes_per_second = Some(123_456);
        let (capped, alias) = queue_fingerprints(&config).unwrap();
        config.aggregate_bytes_per_second = Some(123_457);
        let (changed, changed_alias) = queue_fingerprints(&config).unwrap();
        assert_ne!(capped, changed);
        assert_ne!(alias, changed_alias);
        assert_ne!(capped, historical_fields);
        assert_ne!(alias.as_deref(), Some(historical_default));
        config.aggregate_bytes_per_second = Some(123_456);
        config.overrides = Default::default();
        config.policy = Some(TransferPolicy::default());
        assert_eq!(Some(queue_fingerprints(&config).unwrap().0), alias);
    }
}
