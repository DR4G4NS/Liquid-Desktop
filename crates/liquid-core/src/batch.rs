//! Daemon-private batch intentions and atomic submission plans.
use crate::store::StoredJob;
use liquid_protocol::options::{Override, PolicyOrigins, PolicyOverrides, ResolvedOptions};
use liquid_protocol::packages::{BatchOrigin, MAX_PACKAGES, PackageEdit, PackageLabel, valid_name};
use liquid_protocol::queues::{OptionOrigin, Queue, QueuePlacement};
use liquid_protocol::{JobState, Problem, StartMode, Uuid, batch::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Removed entries keep only a small idempotency tombstone. The bounded
/// history prevents a delayed Create from resurrecting a removed intention.
pub const MAX_BATCH_HISTORY: usize = 4096;

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredBatch {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub packages: Vec<PackageLabel>,
    /// Only pending entries may reference an editable label.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assignments: BTreeMap<u16, u64>,
    /// A missing entry is legacy/unknown; a present None is known ungrouped.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub accepted_packages: BTreeMap<u16, Option<PackageLabel>>,
    #[serde(default)]
    pub placement: Option<BatchPlacement>,
    #[serde(default)]
    pub directory_origin: OptionOrigin,
    pub id: Uuid,
    pub revision: u64,
    pub create_key: Uuid,
    pub create_fingerprint: String,
    pub removed: bool,
    pub name: String,
    pub directory: PathBuf,
    pub entries: Vec<StoredBatchEntry>,
    pub last_submission: Option<BatchSubmission>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredBatchEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) metalink: Option<crate::metalink::MetalinkSources>,
    #[serde(default)]
    pub directory_origin: OptionOrigin,
    pub id: u16,
    pub url: String,
    pub destination: PathBuf,
    pub selected: bool,
    pub add_key: Uuid,
    pub job_id: Option<Uuid>,
    pub problem: Option<Problem>,
}

impl StoredBatchEntry {
    pub(crate) fn source_bytes(&self) -> usize {
        self.url.len()
            + self.metalink.as_ref().map_or(0, |reference| {
                reference.sha256.len() + reference.mirrors.iter().map(String::len).sum::<usize>()
            })
    }
}

pub struct BatchSubmissionPlan {
    pub id: Uuid,
    pub expected_revision: u64,
    pub start_mode: StartMode,
    pub entries: Vec<BatchPlannedEntry>,
}

pub enum BatchPlannedEntry {
    New {
        entry_id: u16,
        record: Box<StoredJob>,
        key: Uuid,
        fingerprint: String,
    },
    Start {
        entry_id: u16,
        record: Box<StoredJob>,
    },
    Existing {
        entry_id: u16,
        job_id: Uuid,
    },
    Reject {
        entry_id: u16,
        problem: Problem,
    },
}

pub struct BatchCommit {
    pub batch: StoredBatch,
    pub jobs: Vec<StoredJob>,
    pub cursor: u64,
}

pub(crate) fn problem(code: &str, message: &str, action: &str) -> Problem {
    Problem::new(code, message, action)
}
pub(crate) fn revision_conflict() -> Problem {
    problem(
        "revision_conflict",
        "El lote cambió desde la revisión",
        "Recarga el lote y revisa la selección antes de confirmar",
    )
}
fn invalid_batch() -> Problem {
    problem(
        "invalid_batch",
        "El lote excede los límites o contiene controles no admitidos",
        "Usa hasta128 líneas y64KiB de texto, sin controles distintos de saltos de línea",
    )
}

fn invalid_xml() -> Problem {
    problem(
        "invalid_link_xml",
        "Documento XML de enlaces no admitido",
        "Usa Metalink 4 en UTF-8 y sin DTD, con hasta 64 KiB y 4096 nodos XML",
    )
}

pub(crate) fn xml_document(input: &str) -> Result<roxmltree::Document<'_>, Problem> {
    if input.len() > MAX_BATCH_TEXT_BYTES {
        return Err(invalid_xml());
    }
    roxmltree::Document::parse_with_options(
        input,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 4096,
            ..Default::default()
        },
    )
    .map_err(|_| invalid_xml())
}

pub(crate) fn create(
    text: String,
    directory: PathBuf,
    name: String,
    key: Uuid,
) -> Result<StoredBatch, Problem> {
    if text.len() > MAX_BATCH_TEXT_BYTES
        || name.len() > MAX_BATCH_NAME_BYTES
        || name.chars().any(char::is_control)
    {
        return Err(invalid_batch());
    }
    let create_fingerprint = fingerprint(&text, &directory, &name);
    let marker = crate::service::normalize_destination(directory.join("liquid-batch-check.bin"))?;
    let directory = marker.parent().ok_or_else(invalid_batch)?.to_path_buf();
    let mut entries = Vec::new();
    let mut add_entry = |url: String, name: String, metalink| {
        let error = crate::service::validate_new_url(&url).err();
        entries.push(StoredBatchEntry {
            id: (entries.len() + 1) as u16,
            directory_origin: OptionOrigin::Explicit,
            url,
            destination: directory.join(name),
            metalink,
            selected: error.is_none(),
            add_key: Uuid::new_v4(),
            job_id: None,
            problem: error,
        });
    };
    if liquid_protocol::batch_input::is_xml_capture(&text) {
        let document = xml_document(&text)?;
        let root = document.root_element();
        match root.tag_name().name() {
            "metalink" => {
                for file in crate::metalink::parse_root(root)? {
                    add_entry(file.url, file.name, Some(file.sources));
                }
            }
            _ => return Err(invalid_xml()),
        }
    } else {
        if text
            .chars()
            .any(|c| c.is_control() && c != '\r' && c != '\n')
        {
            return Err(invalid_batch());
        }
        for (index, url) in text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .enumerate()
        {
            if index >= MAX_BATCH_ENTRIES || url.len() > 8192 {
                return Err(invalid_batch());
            }
            add_entry(
                url.to_owned(),
                suggested_name(url, (index + 1) as u16),
                None,
            );
        }
        if entries.is_empty() {
            return Err(invalid_batch());
        }
    }
    Ok(StoredBatch {
        packages: Vec::new(),
        assignments: BTreeMap::new(),
        accepted_packages: BTreeMap::new(),
        placement: None,
        directory_origin: OptionOrigin::Explicit,
        id: Uuid::new_v4(),
        revision: 1,
        create_key: key,
        create_fingerprint,
        removed: false,
        name: if name.trim().is_empty() {
            "Links".into()
        } else {
            name
        },
        directory,
        entries,
        last_submission: None,
    })
}

pub(crate) fn fingerprint(text: &str, directory: &std::path::Path, name: &str) -> String {
    use sha2::Digest;
    let mut hash = sha2::Sha256::new();
    hash.update(text.as_bytes());
    hash.update([0]);
    hash.update(directory.to_string_lossy().as_bytes());
    hash.update([0]);
    hash.update(name.as_bytes());
    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) fn configured_fingerprint(
    text: &str,
    directory: &BatchDirectory,
    name: &str,
    options: &BatchQueueOptions,
) -> Result<String, Problem> {
    if text.len() > MAX_BATCH_TEXT_BYTES || name.len() > MAX_BATCH_NAME_BYTES {
        return Err(invalid_batch());
    }
    validate_policy_input(options)?;
    if options.patch.is_some() {
        return Err(problem(
            "invalid_batch_patch",
            "Un patch necesita un lote existente",
            "Crea el lote con campos completos y usa Configurar para una edición parcial",
        ));
    }
    // A revision is a precondition for first acceptance, not a new intention.
    if options.fields.is_some() {
        let encoded = serde_json::to_vec(&(
            text,
            directory,
            name,
            options.selection.queue_id,
            options.priority,
            &options.fields,
            &options.patch,
        ))
        .map_err(|_| invalid_batch())?;
        return Ok(format!("batch-queue-fields-v1:{}", digest(&encoded)));
    }
    let encoded = serde_json::to_vec(&(
        text,
        directory,
        name,
        options.selection.queue_id,
        options.priority,
        &options.policy_override,
    ))
    .map_err(|_| invalid_batch())?;
    Ok(format!("batch-queue-v1:{}", digest(&encoded)))
}

pub(crate) fn configured_legacy_fingerprint(
    text: &str,
    directory: &BatchDirectory,
    name: &str,
    options: &BatchQueueOptions,
) -> Result<Option<String>, Problem> {
    validate_policy_input(options)?;
    if options.patch.is_some() {
        return Ok(None);
    }
    let policy = match &options.fields {
        Some(fields) => match crate::options::legacy_policy(fields) {
            Some(policy) => policy,
            None => return Ok(None),
        },
        None => options.policy_override.clone(),
    };
    let mut legacy = options.clone();
    legacy.fields = None;
    legacy.patch = None;
    legacy.configuration_stamp = None;
    legacy.policy_override = policy;
    configured_fingerprint(text, directory, name, &legacy).map(Some)
}

fn validate_policy_input(options: &BatchQueueOptions) -> Result<(), Problem> {
    if (options.fields.is_some() && options.policy_override.is_some())
        || (options.patch.is_some()
            && (options.fields.is_some() || options.policy_override.is_some()))
    {
        return Err(problem(
            "ambiguous_transfer_overrides",
            "Hay opciones completas, por campo o patch simultáneas",
            "Usa una sola representación de la personalización del lote",
        ));
    }
    Ok(())
}

fn policy_fields(options: &BatchQueueOptions) -> Result<PolicyOverrides, Problem> {
    validate_policy_input(options)?;
    let fields = options.fields.clone().unwrap_or_else(|| {
        options
            .policy_override
            .as_ref()
            .map(PolicyOverrides::from_policy)
            .unwrap_or_default()
    });
    fields.validate()?;
    Ok(fields)
}

fn mark_batch_fields(origins: &mut PolicyOrigins, fields: &PolicyOverrides, origin: OptionOrigin) {
    if matches!(&fields.mode, Override::Set(_)) {
        origins.mode = origin;
    }
    if matches!(&fields.max_streams, Override::Set(_)) {
        origins.max_streams = origin;
    }
    if matches!(&fields.bytes_per_second, Override::Set(_)) {
        origins.bytes_per_second = origin;
    }
}
fn digest(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn applied(queue: &Queue, options: &BatchQueueOptions) -> Result<BatchPlacement, Problem> {
    if options.fields.is_some() || options.patch.is_some() {
        return Err(crate::options::preview_required());
    }
    let (policy, policy_origin) =
        crate::queues::resolve_policy(queue, options.selection, options.policy_override.as_ref())?;
    Ok(BatchPlacement {
        policy_origins: None,
        configuration_stamp: None,
        queue_id: queue.id,
        queue_revision: queue.revision,
        priority: options.priority,
        policy,
        policy_origin,
    })
}
fn queue_directory(queue: &Queue) -> Result<PathBuf, Problem> {
    queue.config.directory.clone().ok_or_else(|| {
        problem(
            "queue_directory_missing",
            "La cola no tiene carpeta predeterminada",
            "Configura su carpeta o conserva un destino explícito",
        )
    })
}
pub(crate) fn create_to_queue(
    text: String,
    directory: BatchDirectory,
    name: String,
    key: Uuid,
    options: BatchQueueOptions,
    queue: Queue,
    fingerprint: String,
) -> Result<StoredBatch, Problem> {
    let placement = applied(&queue, &options)?;
    let (directory, origin) = match directory {
        BatchDirectory::Explicit { path } => (path, OptionOrigin::Explicit),
        BatchDirectory::Inherited => (
            queue_directory(&queue)?,
            OptionOrigin::Queue {
                id: queue.id,
                revision: queue.revision,
            },
        ),
    };
    let mut batch = create(text, directory, name, key)?;
    batch.create_fingerprint = fingerprint;
    batch.placement = Some(placement);
    batch.directory_origin = origin;
    for entry in &mut batch.entries {
        entry.directory_origin = origin;
    }
    Ok(batch)
}

pub(crate) fn create_to_queue_resolved(
    text: String,
    directory: BatchDirectory,
    name: String,
    key: Uuid,
    options: BatchQueueOptions,
    resolved: ResolvedOptions,
    fingerprint: String,
) -> Result<StoredBatch, Problem> {
    let fields = policy_fields(&options)?;
    if options.patch.is_some() {
        return Err(problem(
            "invalid_batch_patch",
            "Un patch necesita un lote existente",
            "Crea el lote con campos completos y usa Configurar para una edición parcial",
        ));
    }
    if resolved.stamp.queue != options.selection {
        return Err(crate::options::stale());
    }
    resolved.policy.validate()?;
    let (directory, directory_origin) = match directory {
        BatchDirectory::Explicit { path } => (path, OptionOrigin::Explicit),
        BatchDirectory::Inherited => (
            resolved.directory.clone().ok_or_else(|| {
                problem(
                    "queue_directory_missing",
                    "No hay carpeta de transferencia heredada",
                    "Configura global, perfil o cola; también puedes elegir una carpeta explícita",
                )
            })?,
            resolved.directory_origin,
        ),
    };
    let mut batch = create(text, directory, name, key)?;
    let mut origins = resolved.origins;
    mark_batch_fields(
        &mut origins,
        &fields,
        OptionOrigin::Batch {
            id: batch.id,
            revision: 1,
        },
    );
    batch.create_fingerprint = fingerprint;
    batch.placement = Some(BatchPlacement {
        queue_id: options.selection.queue_id,
        queue_revision: options.selection.expected_revision,
        priority: options.priority,
        policy: resolved.policy,
        policy_origin: origins.summary(),
        policy_origins: Some(origins),
        configuration_stamp: Some(resolved.stamp),
    });
    batch.directory_origin = directory_origin;
    for entry in &mut batch.entries {
        entry.directory_origin = directory_origin;
    }
    Ok(batch)
}

fn rebase_pending_directory(
    batch: &mut StoredBatch,
    directory: PathBuf,
    origin: OptionOrigin,
) -> Result<(), Problem> {
    let probe = crate::service::normalize_destination(directory.join(".liquid-batch-queue-check"))?;
    let directory = probe.parent().ok_or_else(invalid_batch)?.to_path_buf();
    for entry in batch
        .entries
        .iter_mut()
        .filter(|entry| entry.job_id.is_none())
    {
        let name = entry.destination.file_name().ok_or_else(invalid_batch)?;
        entry.destination = crate::service::normalize_destination(directory.join(name))?;
        entry.directory_origin = origin;
        entry.problem = crate::service::validate_new_url(&entry.url).err();
    }
    batch.directory = directory;
    batch.directory_origin = origin;
    Ok(())
}

pub(crate) fn configure_queue_resolved(
    mut batch: StoredBatch,
    options: BatchQueueOptions,
    inherit_directory: bool,
    resolved: ResolvedOptions,
) -> Result<StoredBatch, Problem> {
    let fields = policy_fields(&options)?;
    if resolved.stamp.queue != options.selection {
        return Err(crate::options::stale());
    }
    let revision = batch.revision.checked_add(1).ok_or_else(invalid_batch)?;
    let explicit = OptionOrigin::Batch {
        id: batch.id,
        revision,
    };
    let (policy, origins) = if let Some(patch) = &options.patch {
        let current = batch
            .placement
            .as_ref()
            .map(|placement| placement.policy.clone())
            .unwrap_or_default();
        let old_map = batch
            .placement
            .as_ref()
            .and_then(|placement| placement.policy_origins.as_ref());
        let old_origin = batch
            .placement
            .as_ref()
            .map(|placement| placement.policy_origin)
            .unwrap_or(OptionOrigin::Explicit);
        crate::options::patch_policy(&current, old_map, old_origin, &resolved, patch, explicit)?
    } else {
        let mut origins = resolved.origins.clone();
        mark_batch_fields(&mut origins, &fields, explicit);
        resolved.policy.validate()?;
        (resolved.policy.clone(), origins)
    };
    if inherit_directory {
        let directory = resolved.directory.clone().ok_or_else(|| {
            problem(
                "queue_directory_missing",
                "No hay carpeta de transferencia heredada",
                "Configura global, perfil o cola; también puedes conservar las carpetas actuales",
            )
        })?;
        rebase_pending_directory(&mut batch, directory, resolved.directory_origin)?;
    }
    batch.placement = Some(BatchPlacement {
        queue_id: options.selection.queue_id,
        queue_revision: options.selection.expected_revision,
        priority: options.priority,
        policy,
        policy_origin: origins.summary(),
        policy_origins: Some(origins),
        configuration_stamp: Some(resolved.stamp),
    });
    Ok(batch)
}
pub(crate) fn configure_queue(
    mut batch: StoredBatch,
    options: BatchQueueOptions,
    inherit_directory: bool,
    queue: Queue,
) -> Result<StoredBatch, Problem> {
    let placement = applied(&queue, &options)?;
    if inherit_directory {
        let directory = queue_directory(&queue)?;
        let origin = OptionOrigin::Queue {
            id: queue.id,
            revision: queue.revision,
        };
        rebase_pending_directory(&mut batch, directory, origin)?;
    }
    batch.placement = Some(placement);
    Ok(batch)
}

pub(crate) fn entry_placement(batch: &StoredBatch, entry: &StoredBatchEntry) -> QueuePlacement {
    let mut placement = QueuePlacement {
        directory_origin: entry.directory_origin,
        ..Default::default()
    };
    if let Some(applied) = &batch.placement {
        placement.queue_id = applied.queue_id;
        placement.priority = applied.priority;
        placement.policy_origin = applied.policy_origin;
        placement.policy_origins = applied.policy_origins.clone();
    }
    placement
}

fn suggested_name(input: &str, id: u16) -> String {
    let parsed = url::Url::parse(input).ok();
    if let Some(url) = &parsed
        && let Some(host) = url.host_str()
        && liquid_protocol::browser_capture::service_name(
            host.trim_end_matches('.').trim_start_matches("www."),
        )
        .is_some()
    {
        return liquid_protocol::browser_capture::suggested_filename(input)
            .filter(|name| name.len() <= 180)
            .unwrap_or_else(|| format!("download-{id}.bin"));
    }
    let candidate = parsed
        .as_ref()
        .and_then(|u| u.path_segments())
        .and_then(|mut segments| segments.next_back())
        .unwrap_or("");
    let mut name = String::new();
    for c in candidate
        .chars()
        .filter(|c| !c.is_control() && !['/', '\\', '<', '>', ':', '"', '|', '?', '*'].contains(c))
    {
        if name.len() + c.len_utf8() > 180 {
            break;
        }
        name.push(c);
    }
    let trimmed = name.trim_matches([' ', '.']);
    if trimmed.is_empty() {
        return format!("download-{id}.bin");
    }
    let stem = trimmed.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        format!("_{trimmed}")
    } else {
        trimmed.into()
    }
}

pub(crate) fn patch(
    mut batch: StoredBatch,
    entries: Vec<BatchEntryPatch>,
) -> Result<StoredBatch, Problem> {
    if entries.is_empty() || entries.len() > MAX_BATCH_ENTRIES {
        return Err(invalid_batch());
    }
    let mut changed = std::collections::HashSet::new();
    for edit in entries {
        let replaces_source_or_destination = edit.url.is_some() || edit.destination.is_some();
        if !changed.insert(edit.entry_id) {
            return Err(invalid_batch());
        }
        let row = batch
            .entries
            .iter_mut()
            .find(|row| row.id == edit.entry_id)
            .ok_or_else(invalid_batch)?;
        if row.job_id.is_some() && (edit.url.is_some() || edit.destination.is_some()) {
            return Err(problem(
                "batch_entry_accepted",
                "La entrada ya pertenece a un trabajo",
                "Abre el trabajo para controlarlo; sólo cambia su selección en este lote",
            ));
        }
        if let Some(url) = edit.url {
            if url.len() > 8192 || url.chars().any(char::is_control) {
                return Err(invalid_batch());
            }
            row.url = url.trim().to_owned();
            row.problem = crate::service::validate_new_url(&row.url).err();
        }
        if let Some(destination) = edit.destination {
            row.destination = crate::service::normalize_destination(destination)?;
            row.directory_origin = OptionOrigin::Explicit;
        }
        if let Some(selected) = edit.selected {
            row.selected = selected;
        }
        if replaces_source_or_destination {
            // A rejected submission describes the old intention. After an
            // explicit edit, report current input validity; Submit performs
            // fresh filesystem/conflict checks before accepting it again.
            row.problem = crate::service::validate_new_url(&row.url).err();
        }
    }
    if batch
        .entries
        .iter()
        .map(StoredBatchEntry::source_bytes)
        .sum::<usize>()
        > MAX_BATCH_TEXT_BYTES
    {
        return Err(invalid_batch());
    }
    Ok(batch)
}

fn package_error(code: &str) -> Problem {
    let (message, action) = match code {
        "package_capacity" => (
            "El lote ya tiene 16 paquetes",
            "Retira un paquete sin pendientes o usa uno existente",
        ),
        "package_not_found" => (
            "El paquete no pertenece a este lote",
            "Inspecciona los paquetes actuales y elige su ID",
        ),
        "package_invalid_rows" => (
            "La edición contiene filas no válidas",
            "Revisa los IDs de las entradas del lote",
        ),
        "package_entry_accepted" => (
            "Una fila ya fue aceptada",
            "Edita sólo filas pendientes; consulta la procedencia del trabajo aceptado",
        ),
        "package_not_empty" => (
            "El paquete todavía contiene entradas pendientes",
            "Desasigna o mueve esas filas antes de retirar el paquete",
        ),
        "batch_removed" => (
            "El lote ya fue retirado",
            "Abre otro lote; no se han modificado trabajos",
        ),
        _ => (
            "Los datos del paquete no son válidos",
            "Inspecciona el lote antes de editar",
        ),
    };
    problem(code, message, action)
}

pub(crate) fn validate_packages(batch: &StoredBatch) -> Result<(), Problem> {
    if batch.packages.len() > MAX_PACKAGES
        || batch.assignments.len() > batch.entries.len()
        || batch.accepted_packages.len() > batch.entries.len()
    {
        return Err(package_error("invalid_package_edit"));
    }
    let mut ids = std::collections::HashSet::new();
    let valid = |p: &PackageLabel| p.id > 1 && p.id <= batch.revision && valid_name(&p.name);
    if batch
        .packages
        .iter()
        .any(|p| !valid(p) || !ids.insert(p.id))
        || batch.assignments.iter().any(|(row, id)| {
            !ids.contains(id)
                || !batch
                    .entries
                    .iter()
                    .any(|e| e.id == *row && e.job_id.is_none())
        })
        || batch.accepted_packages.iter().any(|(row, label)| {
            label.as_ref().is_some_and(|p| !valid(p))
                || !batch
                    .entries
                    .iter()
                    .any(|e| e.id == *row && e.job_id.is_some())
        })
    {
        return Err(package_error("invalid_package_edit"));
    }
    Ok(())
}

pub(crate) fn pending_origin(batch: &StoredBatch, entry_id: u16) -> Result<BatchOrigin, Problem> {
    let package = batch
        .assignments
        .get(&entry_id)
        .map(|id| {
            batch
                .packages
                .iter()
                .find(|p| p.id == *id)
                .cloned()
                .ok_or_else(|| package_error("invalid_package_edit"))
        })
        .transpose()?;
    Ok(BatchOrigin {
        batch_id: batch.id,
        entry_id,
        package,
    })
}

pub fn edit_packages(
    current: &StoredBatch,
    expected: u64,
    edit: PackageEdit,
) -> Result<StoredBatch, Problem> {
    if current.removed {
        return Err(package_error("batch_removed"));
    }
    if current.revision != expected {
        return Err(revision_conflict());
    }
    edit.validate()?;
    validate_packages(current)?;
    let next = || {
        expected
            .checked_add(1)
            .ok_or_else(|| package_error("invalid_package_edit"))
    };
    let mut batch = current.clone();
    match edit {
        PackageEdit::Create { name } => {
            if batch.packages.len() >= MAX_PACKAGES {
                return Err(package_error("package_capacity"));
            }
            batch.packages.push(PackageLabel { id: next()?, name });
        }
        PackageEdit::Rename { id, name } => {
            batch
                .packages
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or_else(|| package_error("package_not_found"))?
                .name = name;
        }
        PackageEdit::Assign { package, rows } => {
            if package.is_some_and(|id| !batch.packages.iter().any(|p| p.id == id)) {
                return Err(package_error("package_not_found"));
            }
            for row in rows {
                let entry = batch
                    .entries
                    .iter()
                    .find(|e| e.id == row)
                    .ok_or_else(|| package_error("package_invalid_rows"))?;
                if entry.job_id.is_some() {
                    return Err(package_error("package_entry_accepted"));
                }
                if let Some(id) = package {
                    batch.assignments.insert(row, id);
                } else {
                    batch.assignments.remove(&row);
                }
            }
        }
        PackageEdit::Remove { id } => {
            let index = batch
                .packages
                .iter()
                .position(|p| p.id == id)
                .ok_or_else(|| package_error("package_not_found"))?;
            if batch.assignments.values().any(|&assigned| assigned == id) {
                return Err(package_error("package_not_empty"));
            }
            batch.packages.remove(index);
        }
    }
    if current.packages != batch.packages || current.assignments != batch.assignments {
        batch.revision = next()?;
    }
    validate_packages(&batch)?;
    Ok(batch)
}

pub(crate) fn summary(batch: &StoredBatch) -> BatchSummary {
    BatchSummary {
        id: batch.id,
        revision: batch.revision,
        name: batch.name.clone(),
        entries: batch.entries.len() as u16,
        selected: batch.entries.iter().filter(|e| e.selected).count() as u16,
        accepted: batch.entries.iter().filter(|e| e.job_id.is_some()).count() as u16,
    }
}

pub(crate) fn view(batch: &StoredBatch, jobs: &[StoredJob]) -> Result<Batch, Problem> {
    let entries = batch
        .entries
        .iter()
        .map(|entry| {
            let mut duplicates = Vec::new();
            for kind in [DuplicateKind::SameInputUrl, DuplicateKind::SameDestination] {
                if let Some(other) = batch.entries.iter().find(|other| {
                    other.id != entry.id
                        && match kind {
                            DuplicateKind::SameInputUrl => other.url == entry.url,
                            DuplicateKind::SameDestination => {
                                other.destination == entry.destination
                            }
                        }
                }) {
                    duplicates.push(DuplicateEvidence {
                        kind: kind.clone(),
                        target: DuplicateTarget::Entry { entry_id: other.id },
                    });
                }
                if let Some(other) = jobs.iter().find(|other| {
                    Some(other.job.id) != entry.job_id
                        && match kind {
                            DuplicateKind::SameInputUrl => other.url == entry.url,
                            DuplicateKind::SameDestination => {
                                other.job.destination == entry.destination
                            }
                        }
                }) {
                    duplicates.push(DuplicateEvidence {
                        kind,
                        target: DuplicateTarget::Job {
                            job_id: other.job.id,
                        },
                    });
                }
            }
            let placement = entry_placement(batch, entry);
            Ok(BatchEntry {
                metalink: entry
                    .metalink
                    .as_ref()
                    .map(|reference| reference.review())
                    .transpose()?,
                current_job: None,
                retired_record: None,
                directory_origin: placement.directory_origin,
                placement,
                id: entry.id,
                name: entry
                    .destination
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("download")
                    .into(),
                source: crate::service::validate_new_url(&entry.url)
                    .map(|(_, origin)| origin)
                    .unwrap_or_default(),
                destination: entry.destination.clone(),
                selected: entry.selected,
                job_id: entry.job_id,
                problem: entry.problem.clone(),
                duplicates,
                total: entry
                    .job_id
                    .and_then(|id| jobs.iter().find(|job| job.job.id == id))
                    .and_then(|job| job.job.total),
            })
        })
        .collect::<Result<_, Problem>>()?;
    Ok(Batch {
        placement: batch.placement.clone(),
        directory_origin: batch.directory_origin,
        id: batch.id,
        revision: batch.revision,
        name: batch.name.clone(),
        directory: batch.directory.clone(),
        entries,
        last_submission: batch.last_submission.clone(),
    })
}

#[cfg(test)]
pub(crate) fn plan(
    batch: &StoredBatch,
    jobs: &[StoredJob],
    expected_revision: u64,
    mode: StartMode,
) -> Result<BatchSubmissionPlan, Problem> {
    plan_with_blocked(batch, jobs, expected_revision, mode, &Default::default())
}

#[cfg(test)]
pub(crate) fn plan_with_blocked(
    batch: &StoredBatch,
    jobs: &[StoredJob],
    expected_revision: u64,
    mode: StartMode,
    blocked_entries: &std::collections::HashSet<u16>,
) -> Result<BatchSubmissionPlan, Problem> {
    plan_with_constraints(
        batch,
        jobs,
        expected_revision,
        mode,
        blocked_entries,
        &Default::default(),
    )
}

pub(crate) fn plan_with_constraints(
    batch: &StoredBatch,
    jobs: &[StoredJob],
    expected_revision: u64,
    mode: StartMode,
    blocked_entries: &std::collections::HashSet<u16>,
    quota_rejected: &std::collections::HashMap<u16, Problem>,
) -> Result<BatchSubmissionPlan, Problem> {
    if !batch.entries.iter().any(|entry| entry.selected) {
        return Err(problem(
            "batch_empty_selection",
            "No hay entradas seleccionadas",
            "Marca las entradas que quieres guardar o iniciar",
        ));
    }
    let mut entries = Vec::new();
    let mut destinations = std::collections::HashSet::new();
    for entry in batch.entries.iter().filter(|entry| entry.selected) {
        if let Some(id) = entry.job_id {
            destinations.insert(entry.destination.clone());
            let record = jobs.iter().find(|job| job.job.id == id);
            entries.push(
                if let Some(record) = record.filter(|record| {
                    mode == StartMode::Immediate && record.job.state == JobState::Held
                }) {
                    BatchPlannedEntry::Start {
                        entry_id: entry.id,
                        record: Box::new(record.clone()),
                    }
                } else {
                    BatchPlannedEntry::Existing {
                        entry_id: entry.id,
                        job_id: id,
                    }
                },
            );
            continue;
        }
        if let Some(problem) = quota_rejected.get(&entry.id) {
            entries.push(BatchPlannedEntry::Reject {
                entry_id: entry.id,
                problem: problem.clone(),
            });
            continue;
        }
        if blocked_entries.contains(&entry.id) {
            entries.push(BatchPlannedEntry::Reject {
                entry_id: entry.id,
                problem: problem("batch_destination_conflict", "Otro trabajo seleccionado o pendiente usa ese destino", "Cambia el nombre o desmarca una entrada; las URLs coincidentes pueden conservarse con destinos distintos"),
            });
            continue;
        }
        let prepared = crate::service::prepare_add(
            mode,
            entry.url.clone(),
            entry.destination.clone(),
            entry
                .metalink
                .as_ref()
                .map(|sources| sources.sha256.clone()),
            batch
                .placement
                .as_ref()
                .map(|applied| applied.policy.clone())
                .unwrap_or_default(),
        );
        let prepared = prepared.and_then(|(mut record, mut fingerprint)| {
            if let Some(sources) = &entry.metalink {
                record.job.mirror_origins = sources.review()?.mirror_origins;
                record.mirrors.clone_from(&sources.mirrors);
                fingerprint = format!("metalink-v1:{}", digest(&serde_json::to_vec(&(&fingerprint, &sources.mirrors)).map_err(|_| invalid_batch())?));
            }
            record.job.placement = entry_placement(batch, entry);
            if let Some(applied) = &batch.placement {
                let namespace = if applied.policy_origins.is_some() || applied.configuration_stamp.is_some() {
                    "batch-queue-row-fields-v1"
                } else {
                    "batch-queue-row-v1"
                };
                fingerprint = format!("{namespace}:{}", digest(&serde_json::to_vec(&(fingerprint, applied, entry.directory_origin)).map_err(|_| invalid_batch())?));
            }
            if destinations.contains(&record.job.destination)
                || jobs.iter().any(|job| !job.job.state.is_terminal() && job.job.destination == record.job.destination)
            { return Err(problem("batch_destination_conflict", "Otro trabajo seleccionado o pendiente usa ese destino", "Cambia el nombre o desmarca una entrada; las URLs coincidentes pueden conservarse con destinos distintos")); }
            if record.job.destination.try_exists().map_err(|_| invalid_batch())? {
                return Err(problem("destination_exists", "El destino ya existe; no se ha sobrescrito", "Elige otro nombre o mueve el archivo existente"));
            }
            destinations.insert(record.job.destination.clone());
            Ok((record, fingerprint))
        });
        entries.push(match prepared {
            Ok((record, fingerprint)) => BatchPlannedEntry::New {
                entry_id: entry.id,
                record: Box::new(record),
                key: entry.add_key,
                fingerprint,
            },
            Err(problem) => BatchPlannedEntry::Reject {
                entry_id: entry.id,
                problem,
            },
        });
    }
    Ok(BatchSubmissionPlan {
        id: batch.id,
        expected_revision,
        start_mode: mode,
        entries,
    })
}

#[cfg(test)]
mod field_tests {
    use super::*;
    use crate::options::Catalog;
    use liquid_protocol::{
        TransferMode, TransferPolicy,
        options::{
            PolicyPatch, TransferDefaults, TransferOverrides, TransferProfile,
            TransferProfileConfig,
        },
        queues::Priority,
    };

    fn options(queue: &Queue) -> BatchQueueOptions {
        BatchQueueOptions {
            patch: None,
            fields: None,
            configuration_stamp: None,
            selection: queue.selection(),
            priority: Priority::Normal,
            policy_override: None,
        }
    }

    fn catalog(directory: &std::path::Path) -> (Catalog, Queue) {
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
                    directory: Override::Set(Some(directory.to_path_buf())),
                },
            },
        };
        let mut queue = Queue::general();
        queue.revision = 3;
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
    fn fingerprints_keep_literal_v1_projection_and_ignore_only_configuration_preconditions() {
        let mut queue = Queue::general();
        let mut request = options(&queue);
        let directory = BatchDirectory::Inherited;
        let text = "https://example.test/a?x=1&b=%20";
        let legacy = configured_fingerprint(text, &directory, "Links", &request).unwrap();
        // Independently calculated from the exact IPC10 tuple, not from the
        // serializer of the newly extended options struct.
        assert_eq!(
            legacy,
            "batch-queue-v1:edbfa6491a04216d50cf2a02445e8f87149dd318e6685fdbb62c25ce1fc14d17"
        );
        request.fields = Some(PolicyOverrides::default());
        let fields = configured_fingerprint(text, &directory, "Links", &request).unwrap();
        assert_ne!(fields, legacy);
        assert!(fields.starts_with("batch-queue-fields-v1:"));
        assert_eq!(
            configured_legacy_fingerprint(text, &directory, "Links", &request).unwrap(),
            Some(legacy)
        );
        queue.revision = 90;
        request.selection = queue.selection();
        request.configuration_stamp = Some(liquid_protocol::options::ConfigurationStamp {
            global_revision: 30,
            queue: queue.selection(),
            profile: Some(liquid_protocol::options::ProfileSelection {
                id: Uuid::new_v4(),
                revision: 40,
            }),
        });
        assert_eq!(
            configured_fingerprint(text, &directory, "Links", &request).unwrap(),
            fields
        );
        let policy = TransferPolicy {
            mode: TransferMode::Sequential,
            max_streams: 1,
            bytes_per_second: None,
        };
        request.fields = Some(PolicyOverrides::from_policy(&policy));
        let projected = configured_legacy_fingerprint(text, &directory, "Links", &request)
            .unwrap()
            .unwrap();
        let mut old = request.clone();
        old.fields = None;
        old.policy_override = Some(policy);
        assert_eq!(
            projected,
            configured_fingerprint(text, &directory, "Links", &old).unwrap()
        );
        request.fields = Some(PolicyOverrides {
            max_streams: Override::Set(4),
            ..Default::default()
        });
        assert!(
            configured_legacy_fingerprint(text, &directory, "Links", &request)
                .unwrap()
                .is_none()
        );
        request.policy_override = Some(TransferPolicy::default());
        assert_eq!(
            configured_fingerprint(text, &directory, "Links", &request)
                .unwrap_err()
                .code,
            "ambiguous_transfer_overrides"
        );
        request.policy_override = None;
        request.patch = Some(PolicyPatch::default());
        assert_eq!(
            configured_fingerprint(text, &directory, "Links", &request)
                .unwrap_err()
                .code,
            "ambiguous_transfer_overrides"
        );
        request.fields = None;
        assert_eq!(
            configured_fingerprint(text, &directory, "Links", &request)
                .unwrap_err()
                .code,
            "invalid_batch_patch"
        );
        assert!(
            configured_legacy_fingerprint(text, &directory, "Links", &request)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn resolved_creation_marks_only_explicit_fields_as_batch_and_copies_sources_into_jobs() {
        let directory = tempfile::tempdir().unwrap();
        let (catalog, queue) = catalog(directory.path());
        let fields = PolicyOverrides {
            mode: Override::Set(TransferMode::Sequential),
            ..Default::default()
        };
        let resolved = catalog
            .resolve(&queue, &fields, OptionOrigin::Explicit)
            .unwrap();
        let mut request = options(&queue);
        request.fields = Some(fields);
        request.configuration_stamp = Some(resolved.stamp.clone());
        let fingerprint = configured_fingerprint(
            "https://example.test/a.bin",
            &BatchDirectory::Inherited,
            "Fields",
            &request,
        )
        .unwrap();
        let batch = create_to_queue_resolved(
            "https://example.test/a.bin".into(),
            BatchDirectory::Inherited,
            "Fields".into(),
            Uuid::new_v4(),
            request,
            resolved.clone(),
            fingerprint,
        )
        .unwrap();
        let applied = batch.placement.as_ref().unwrap();
        let source = applied.policy_origins.as_ref().unwrap();
        assert_eq!(
            source.mode,
            OptionOrigin::Batch {
                id: batch.id,
                revision: 1
            }
        );
        assert_eq!(source.max_streams, resolved.origins.max_streams);
        assert_eq!(source.bytes_per_second, resolved.origins.bytes_per_second);
        assert_eq!(applied.policy, resolved.policy);
        assert_eq!(applied.policy_origin, OptionOrigin::Mixed);
        assert_eq!(applied.configuration_stamp.as_ref(), Some(&resolved.stamp));
        assert_eq!(batch.entries[0].directory_origin, resolved.directory_origin);
        let prepared = plan(&batch, &[], batch.revision, StartMode::Held).unwrap();
        let BatchPlannedEntry::New {
            record,
            fingerprint,
            ..
        } = &prepared.entries[0]
        else {
            panic!("new row")
        };
        assert_eq!(record.job.placement.policy_origins.as_ref(), Some(source));
        assert_eq!(record.job.policy, applied.policy);
        assert_eq!(record.job.placement.policy_origin, applied.policy_origin);
        assert!(fingerprint.starts_with("batch-queue-row-fields-v1:"));
    }

    #[test]
    fn partial_batch_patch_keeps_old_sources_and_accepted_destinations_while_resetting_pending_fields()
     {
        let directory = tempfile::tempdir().unwrap();
        let old_directory = directory.path().join("old");
        let next_directory = directory.path().join("next");
        std::fs::create_dir(&old_directory).unwrap();
        std::fs::create_dir(&next_directory).unwrap();
        let (mut catalog, queue) = catalog(&old_directory);
        let fields = PolicyOverrides {
            mode: Override::Set(TransferMode::Sequential),
            ..Default::default()
        };
        let resolved = catalog
            .resolve(&queue, &fields, OptionOrigin::Explicit)
            .unwrap();
        let mut request = options(&queue);
        request.fields = Some(fields);
        let mut batch = create_to_queue_resolved(
            "https://example.test/a.bin\nhttps://example.test/b.bin".into(),
            BatchDirectory::Inherited,
            "Patch".into(),
            Uuid::new_v4(),
            request,
            resolved.clone(),
            "fixture-create".into(),
        )
        .unwrap();
        // A domain fixture identifies one already accepted row. Store tests
        // separately verify actual SQL acceptance, generation and replay.
        let accepted_id = Uuid::new_v4();
        batch.entries[0].job_id = Some(accepted_id);
        batch.revision = 2;
        batch.last_submission = Some(BatchSubmission {
            expected_revision: 1,
            start_mode: StartMode::Held,
            results: vec![BatchEntryResult {
                entry_id: 1,
                status: BatchEntryStatus::Accepted,
                job_id: Some(accepted_id),
                problem: None,
            }],
        });
        let accepted_destination = batch.entries[0].destination.clone();
        let old_origins = batch
            .placement
            .as_ref()
            .unwrap()
            .policy_origins
            .clone()
            .unwrap();
        let journal = serde_json::to_string(&batch.last_submission).unwrap();
        catalog.defaults.revision = 3;
        catalog.defaults.policy.mode = TransferMode::Manual;
        catalog.profiles[0].revision = 4;
        catalog.profiles[0].config.overrides.policy.bytes_per_second =
            Override::Set(Some(512 * 1024));
        catalog.profiles[0].config.overrides.directory =
            Override::Set(Some(next_directory.clone()));
        let base = catalog
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        let mut patch = options(&queue);
        patch.patch = Some(PolicyPatch {
            bytes_per_second: Some(Override::Inherit),
            ..Default::default()
        });
        let kept =
            configure_queue_resolved(batch.clone(), patch.clone(), false, base.clone()).unwrap();
        let applied = kept.placement.as_ref().unwrap();
        let origins = applied.policy_origins.as_ref().unwrap();
        assert_eq!(applied.policy.mode, TransferMode::Sequential);
        assert_eq!(origins.mode, old_origins.mode);
        assert_eq!(origins.max_streams, old_origins.max_streams);
        assert_eq!(applied.policy.bytes_per_second, Some(512 * 1024));
        assert_eq!(origins.bytes_per_second, base.origins.bytes_per_second);
        assert_eq!(kept.directory, batch.directory);
        assert_eq!(
            kept.entries[1].directory_origin,
            batch.entries[1].directory_origin
        );
        patch.patch.as_mut().unwrap().bytes_per_second = Some(Override::Set(None));
        let changed = configure_queue_resolved(batch.clone(), patch, true, base.clone()).unwrap();
        let applied = changed.placement.as_ref().unwrap();
        assert_eq!(applied.policy.bytes_per_second, None);
        assert_eq!(
            applied.policy_origins.as_ref().unwrap().bytes_per_second,
            OptionOrigin::Batch {
                id: batch.id,
                revision: 3
            }
        );
        assert_eq!(
            applied.policy_origins.as_ref().unwrap().mode,
            old_origins.mode
        );
        assert_eq!(changed.entries[0].destination, accepted_destination);
        assert_eq!(
            changed.entries[0].directory_origin,
            batch.entries[0].directory_origin
        );
        assert_eq!(
            changed.entries[1].destination,
            next_directory.canonicalize().unwrap().join("b.bin")
        );
        assert_eq!(changed.entries[1].directory_origin, base.directory_origin);
        for (old, new) in batch.entries.iter().zip(&changed.entries) {
            assert_eq!(old.add_key, new.add_key);
            assert_eq!(old.job_id, new.job_id);
        }
        assert_eq!(
            serde_json::to_string(&changed.last_submission).unwrap(),
            journal
        );
        assert_eq!(
            changed.revision, batch.revision,
            "Store assigns the accepted revision"
        );
    }

    #[test]
    fn resolved_inputs_reject_wrong_selection_or_patch_create_and_keep_legacy_rows_literal() {
        let directory = tempfile::tempdir().unwrap();
        let (catalog, queue) = catalog(directory.path());
        let resolved = catalog
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        let mut wrong = options(&queue);
        wrong.selection.expected_revision += 1;
        assert_eq!(
            create_to_queue_resolved(
                "https://example.test/a.bin".into(),
                BatchDirectory::Inherited,
                "Stale".into(),
                Uuid::new_v4(),
                wrong,
                resolved.clone(),
                "fixture".into()
            )
            .err()
            .unwrap()
            .code,
            "configuration_conflict"
        );
        let mut patch = options(&queue);
        patch.patch = Some(PolicyPatch::default());
        assert_eq!(
            create_to_queue_resolved(
                "https://example.test/a.bin".into(),
                BatchDirectory::Inherited,
                "Patch".into(),
                Uuid::new_v4(),
                patch,
                resolved,
                "fixture".into()
            )
            .err()
            .unwrap()
            .code,
            "invalid_batch_patch"
        );
        let mut no_directory = catalog.clone();
        no_directory.defaults.directory = None;
        no_directory.profiles[0].config.overrides.directory = Override::Set(None);
        let resolved = no_directory
            .resolve(&queue, &PolicyOverrides::default(), OptionOrigin::Explicit)
            .unwrap();
        assert_eq!(
            create_to_queue_resolved(
                "https://example.test/a.bin".into(),
                BatchDirectory::Inherited,
                "Missing".into(),
                Uuid::new_v4(),
                options(&queue),
                resolved.clone(),
                "fixture".into()
            )
            .err()
            .unwrap()
            .code,
            "queue_directory_missing"
        );
        let explicit = create_to_queue_resolved(
            "https://example.test/a.bin".into(),
            BatchDirectory::Explicit {
                path: directory.path().to_path_buf(),
            },
            "Explicit".into(),
            Uuid::new_v4(),
            options(&queue),
            resolved,
            "fixture".into(),
        )
        .unwrap();
        assert_eq!(explicit.directory_origin, OptionOrigin::Explicit);
        let mut legacy_queue = Queue::general();
        legacy_queue.config.directory = Some(directory.path().to_path_buf());
        let legacy = create_to_queue(
            "https://example.test/old.bin".into(),
            BatchDirectory::Inherited,
            "Legacy".into(),
            Uuid::new_v4(),
            options(&legacy_queue),
            legacy_queue,
            "legacy".into(),
        )
        .unwrap();
        let serialized = serde_json::to_value(legacy.placement.as_ref().unwrap()).unwrap();
        assert!(serialized.get("policy_origins").is_none());
        assert!(serialized.get("configuration_stamp").is_none());
        let prepared = plan(&legacy, &[], legacy.revision, StartMode::Held).unwrap();
        let BatchPlannedEntry::New {
            record,
            fingerprint,
            ..
        } = &prepared.entries[0]
        else {
            panic!("new legacy row")
        };
        assert!(record.job.placement.policy_origins.is_none());
        assert!(fingerprint.starts_with("batch-queue-row-v1:"));
    }
}
