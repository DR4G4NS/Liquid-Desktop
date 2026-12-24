//! The single resolver for live configuration and explicit snapshot patches.
use liquid_protocol::{
    Problem, TransferPolicy,
    options::{
        ConfigurationStamp, Override, PolicyOrigins, PolicyOverrides, PolicyPatch,
        ProfileSelection, ResolvedOptions, TransferDefaults, TransferOverrides, TransferProfile,
        TransferProfileSummary,
    },
    queues::{OptionOrigin, Queue},
};

#[derive(Clone, Default)]
pub(crate) struct Catalog {
    pub defaults: TransferDefaults,
    pub profiles: Vec<TransferProfile>,
}

pub(crate) fn preview_required() -> Problem {
    Problem::new(
        "options_preview_required",
        "Las opciones requieren una vista previa actualizada",
        "Obtén preview y confirma su sello; una clave ya aceptada se reconcilia primero",
    )
}
pub(crate) fn stale() -> Problem {
    Problem::new(
        "configuration_conflict",
        "Cambió la configuración de transferencia",
        "Actualiza la vista previa; conserva los campos y confirma los valores nuevos",
    )
}
pub(crate) fn profile_missing() -> Problem {
    Problem::new(
        "transfer_profile_not_found",
        "El perfil de transferencia no está disponible",
        "Elige otro perfil o restablece la referencia de la cola",
    )
}

fn apply_policy(
    policy: &mut TransferPolicy,
    origins: &mut PolicyOrigins,
    fields: &PolicyOverrides,
    origin: OptionOrigin,
) {
    if let Override::Set(value) = fields.mode {
        policy.mode = value;
        origins.mode = origin;
    }
    if let Override::Set(value) = fields.max_streams {
        policy.max_streams = value;
        origins.max_streams = origin;
    }
    if let Override::Set(value) = fields.bytes_per_second {
        policy.bytes_per_second = value;
        origins.bytes_per_second = origin;
    }
}
fn layer(resolved: &mut ResolvedOptions, fields: &TransferOverrides, origin: OptionOrigin) {
    apply_policy(
        &mut resolved.policy,
        &mut resolved.origins,
        &fields.policy,
        origin,
    );
    if let Override::Set(value) = &fields.directory {
        resolved.directory = value.clone();
        resolved.directory_origin = origin;
    }
}
impl Catalog {
    pub fn resolve(
        &self,
        queue: &Queue,
        fields: &PolicyOverrides,
        explicit: OptionOrigin,
    ) -> Result<ResolvedOptions, Problem> {
        fields.validate()?;
        queue.config.validate()?;
        self.defaults.validate()?;
        let global = OptionOrigin::GlobalRevision {
            revision: self.defaults.revision,
        };
        let mut resolved = ResolvedOptions {
            policy: self.defaults.policy.clone(),
            origins: PolicyOrigins::uniform(global),
            directory: self.defaults.directory.clone(),
            directory_origin: global,
            stamp: ConfigurationStamp {
                global_revision: self.defaults.revision,
                queue: queue.selection(),
                profile: None,
            },
        };
        if let Some(id) = queue.config.profile {
            let profile = self
                .profiles
                .iter()
                .find(|profile| profile.id == id)
                .ok_or_else(profile_missing)?;
            profile.config.validate()?;
            resolved.stamp.profile = Some(ProfileSelection {
                id,
                revision: profile.revision,
            });
            layer(
                &mut resolved,
                &profile.config.overrides,
                OptionOrigin::Profile {
                    id,
                    revision: profile.revision,
                },
            );
        }
        let origin = OptionOrigin::Queue {
            id: queue.id,
            revision: queue.revision,
        };
        if let Some(policy) = &queue.config.policy {
            apply_policy(
                &mut resolved.policy,
                &mut resolved.origins,
                &PolicyOverrides::from_policy(policy),
                origin,
            );
        }
        if let Some(directory) = &queue.config.directory {
            resolved.directory = Some(directory.clone());
            resolved.directory_origin = origin;
        }
        layer(&mut resolved, &queue.config.overrides, origin);
        apply_policy(
            &mut resolved.policy,
            &mut resolved.origins,
            fields,
            explicit,
        );
        resolved.policy.validate()?;
        Ok(resolved)
    }
    pub fn validate_stamp(
        &self,
        queue: &Queue,
        stamp: Option<&ConfigurationStamp>,
    ) -> Result<(), Problem> {
        let supplied = stamp.ok_or_else(preview_required)?;
        let current = self
            .resolve(queue, &PolicyOverrides::default(), OptionOrigin::Explicit)?
            .stamp;
        if supplied != &current {
            return Err(stale());
        }
        Ok(())
    }
    pub fn requires_fields(&self, queue: &Queue) -> bool {
        self.defaults.revision != 1
            || queue.config.profile.is_some()
            || !queue.config.overrides.is_empty()
    }
    pub fn summaries(&self) -> Result<Vec<TransferProfileSummary>, Problem> {
        self.profiles
            .iter()
            .map(|profile| {
                let mut queue = Queue::general();
                queue.config.profile = Some(profile.id);
                let effective =
                    self.resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)?;
                Ok(TransferProfileSummary {
                    profile: profile.clone(),
                    policy: effective.policy,
                    origins: effective.origins,
                    directory: effective.directory,
                    directory_origin: effective.directory_origin,
                })
            })
            .collect()
    }
}

/// None preserves values and their historical sources; Inherit copies only the
/// selected field from the current base, Set records this explicit operation.
pub(crate) fn patch_policy(
    current: &TransferPolicy,
    origins: Option<&PolicyOrigins>,
    summary: OptionOrigin,
    base: &ResolvedOptions,
    patch: &PolicyPatch,
    explicit: OptionOrigin,
) -> Result<(TransferPolicy, PolicyOrigins), Problem> {
    let mut policy = current.clone();
    let mut source = origins
        .cloned()
        .unwrap_or_else(|| PolicyOrigins::uniform(summary));
    if let Some(field) = &patch.mode {
        match field {
            Override::Inherit => {
                policy.mode = base.policy.mode;
                source.mode = base.origins.mode
            }
            Override::Set(value) => {
                policy.mode = *value;
                source.mode = explicit
            }
        }
    }
    if let Some(field) = &patch.max_streams {
        match field {
            Override::Inherit => {
                policy.max_streams = base.policy.max_streams;
                source.max_streams = base.origins.max_streams
            }
            Override::Set(value) => {
                policy.max_streams = *value;
                source.max_streams = explicit
            }
        }
    }
    if let Some(field) = &patch.bytes_per_second {
        match field {
            Override::Inherit => {
                policy.bytes_per_second = base.policy.bytes_per_second;
                source.bytes_per_second = base.origins.bytes_per_second
            }
            Override::Set(value) => {
                policy.bytes_per_second = *value;
                source.bytes_per_second = explicit
            }
        }
    }
    policy.validate()?;
    Ok((policy, source))
}

/// Exactly the old group intention, when a field request has one. Used only to
/// reconcile accepted keys; partial new inheritance never invents an old group.
pub(crate) fn legacy_policy(fields: &PolicyOverrides) -> Option<Option<TransferPolicy>> {
    match (&fields.mode, &fields.max_streams, &fields.bytes_per_second) {
        (Override::Inherit, Override::Inherit, Override::Inherit) => Some(None),
        (Override::Set(mode), Override::Set(max_streams), Override::Set(rate)) => {
            Some(Some(TransferPolicy {
                mode: *mode,
                max_streams: *max_streams,
                bytes_per_second: *rate,
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{TransferMode, Uuid, options::TransferProfileConfig};
    fn setup() -> (Catalog, Queue) {
        let profile = TransferProfile {
            id: Uuid::new_v4(),
            revision: 2,
            config: TransferProfileConfig {
                name: "Limited".into(),
                overrides: TransferOverrides {
                    policy: PolicyOverrides {
                        bytes_per_second: Override::Set(Some(256 * 1024)),
                        ..Default::default()
                    },
                    directory: Override::Set(Some(std::env::temp_dir())),
                },
            },
        };
        let mut queue = Queue::general();
        queue.config.profile = Some(profile.id);
        queue.config.overrides.policy.max_streams = Override::Set(4);
        (
            Catalog {
                defaults: TransferDefaults::default(),
                profiles: vec![profile],
            },
            queue,
        )
    }
    #[test]
    fn fields_resolve_layers_and_explicit_unlimited_is_not_inherit() {
        let (catalog, queue) = setup();
        let inherited = catalog
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        assert_eq!(inherited.policy.bytes_per_second, Some(256 * 1024));
        assert_eq!(inherited.policy.max_streams, 4);
        assert!(matches!(
            inherited.origins.mode,
            OptionOrigin::GlobalRevision { revision: 1 }
        ));
        assert!(matches!(
            inherited.origins.bytes_per_second,
            OptionOrigin::Profile { revision: 2, .. }
        ));
        assert!(matches!(
            inherited.origins.max_streams,
            OptionOrigin::Queue { .. }
        ));
        let unlimited = catalog
            .resolve(
                &queue,
                &PolicyOverrides {
                    bytes_per_second: Override::Set(None),
                    ..Default::default()
                },
                OptionOrigin::Explicit,
            )
            .unwrap();
        assert_eq!(unlimited.policy.bytes_per_second, None);
        assert_eq!(unlimited.origins.bytes_per_second, OptionOrigin::Explicit);
        assert_eq!(unlimited.origins.summary(), OptionOrigin::Mixed);
        assert_eq!(unlimited.directory_origin, inherited.directory_origin);
    }
    #[test]
    fn partial_reset_retains_other_applied_values_and_sources() {
        let (mut catalog, queue) = setup();
        let old = catalog
            .resolve(
                &queue,
                &PolicyOverrides {
                    mode: Override::Set(TransferMode::Sequential),
                    ..Default::default()
                },
                OptionOrigin::Explicit,
            )
            .unwrap();
        catalog.defaults.revision = 3;
        catalog.defaults.policy.mode = TransferMode::Manual;
        catalog.profiles[0].revision = 3;
        catalog.profiles[0].config.overrides.policy.bytes_per_second =
            Override::Set(Some(512 * 1024));
        let base = catalog
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        let (policy, sources) = patch_policy(
            &old.policy,
            Some(&old.origins),
            old.origins.summary(),
            &base,
            &PolicyPatch {
                bytes_per_second: Some(Override::Inherit),
                ..Default::default()
            },
            OptionOrigin::Explicit,
        )
        .unwrap();
        assert_eq!(policy.mode, TransferMode::Sequential);
        assert_eq!(sources.mode, old.origins.mode);
        assert_eq!(policy.bytes_per_second, Some(512 * 1024));
        assert_eq!(sources.max_streams, old.origins.max_streams);
        assert!(catalog.validate_stamp(&queue, Some(&old.stamp)).is_err());
    }
    #[test]
    fn equal_values_keep_distinct_sources_and_legacy_projection_is_exact() {
        let (catalog, queue) = setup();
        let inherited = catalog
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        let fields = PolicyOverrides {
            max_streams: Override::Set(4),
            ..Default::default()
        };
        let explicit = catalog
            .resolve(&queue, &fields, OptionOrigin::Explicit)
            .unwrap();
        assert_eq!(explicit.policy, inherited.policy);
        assert_ne!(explicit.origins, inherited.origins);
        assert!(legacy_policy(&fields).is_none());
        assert_eq!(legacy_policy(&PolicyOverrides::default()), Some(None));
        assert_eq!(
            legacy_policy(&PolicyOverrides::from_policy(&explicit.policy)),
            Some(Some(explicit.policy))
        );
    }
}
