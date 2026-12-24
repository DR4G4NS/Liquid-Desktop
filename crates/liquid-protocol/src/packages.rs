//! Package membership is metadata of one reviewed batch. Never a path or a queue.
use crate::{
    Command, Problem, Reply, Uuid,
    batch::{Batch, MAX_BATCH_ENTRIES},
    controls::ControlFailure,
};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, SeqAccess, Visitor},
};
use std::{fmt, marker::PhantomData};
pub const MAX_PACKAGES: usize = 16;
pub const MAX_PACKAGE_NAME_BYTES: usize = 128;

fn bounded<'de, D: Deserializer<'de>, T: Deserialize<'de>, const N: usize>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    struct Bound<T, const N: usize>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for Bound<T, N> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "at most {N} items")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
            let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(N));
            while let Some(item) = seq.next_element()? {
                if out.len() == N {
                    return Err(A::Error::custom("package list exceeds limit"));
                }
                out.push(item);
            }
            Ok(out)
        }
    }
    d.deserialize_seq(Bound::<T, N>(PhantomData))
}
fn rows<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    bounded::<_, _, MAX_BATCH_ENTRIES>(d)
}
fn catalog<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<PackageLabel>, D::Error> {
    bounded::<_, _, MAX_PACKAGES>(d)
}
// Fail while decoding, before an authenticated but malformed frame can place
// a frame-sized label in the daemon's command queue.
fn name<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    struct Name;
    impl Visitor<'_> for Name {
        type Value = String;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "at most {MAX_PACKAGE_NAME_BYTES} UTF-8 bytes")
        }
        fn visit_str<E: Error>(self, s: &str) -> Result<String, E> {
            if s.len() > MAX_PACKAGE_NAME_BYTES {
                return Err(E::custom("package name exceeds byte limit"));
            }
            Ok(s.to_owned())
        }
    }
    d.deserialize_str(Name)
}
pub fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len()<=MAX_PACKAGE_NAME_BYTES && s.trim()==s &&
    !s.chars().any(|c|c.is_control() || matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageLabel {
    pub id: u64,
    #[serde(deserialize_with = "name")]
    pub name: String,
}
impl PackageLabel {
    pub fn valid(&self) -> bool {
        self.id > 1 && valid_name(&self.name)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PackageEdit {
    Create {
        #[serde(deserialize_with = "name")]
        name: String,
    },
    Rename {
        id: u64,
        #[serde(deserialize_with = "name")]
        name: String,
    },
    Assign {
        package: Option<u64>,
        #[serde(deserialize_with = "rows")]
        rows: Vec<u16>,
    },
    Remove {
        id: u64,
    },
}
impl PackageEdit {
    pub fn validate(&self) -> Result<(), Problem> {
        match self {
            Self::Create { name } | Self::Rename { name, .. } if !valid_name(name) => {
                Err(Problem::new(
                    "package_invalid_name",
                    "El nombre del paquete no es válido",
                    "Usa entre 1 y 128 bytes, sin controles ni espacios en los extremos",
                ))
            }
            Self::Rename { id: 0, .. }
            | Self::Remove { id: 0 }
            | Self::Assign {
                package: Some(0), ..
            } => Err(Problem::new(
                "package_not_found",
                "El identificador del paquete no es válido",
                "Consulta los paquetes de este lote",
            )),
            Self::Assign { rows, .. }
                if rows.is_empty()
                    || rows.len() > MAX_BATCH_ENTRIES
                    || rows.iter().enumerate().any(|(i, r)| {
                        *r == 0 || usize::from(*r) > MAX_BATCH_ENTRIES || rows[..i].contains(r)
                    }) =>
            {
                Err(Problem::new(
                    "package_invalid_rows",
                    "Las filas no son válidas",
                    "Indica entre 1 y 128 filas distintas del mismo lote",
                ))
            }
            _ => Ok(()),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchOrigin {
    pub batch_id: Uuid,
    pub entry_id: u16,
    pub package: Option<PackageLabel>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobOriginDetail {
    pub request_id: Uuid,
    pub id: Uuid,
    pub origin: Option<BatchOrigin>,
}
impl JobOriginDetail {
    pub fn matches(&self, request_id: Uuid, id: Uuid) -> bool {
        !id.is_nil()
            && !request_id.is_nil()
            && self.id == id
            && self.request_id == request_id
            && self.origin.as_ref().is_none_or(|o| {
                !o.batch_id.is_nil()
                    && o.entry_id > 0
                    && usize::from(o.entry_id) <= MAX_BATCH_ENTRIES
                    && o.package.as_ref().is_none_or(PackageLabel::valid)
            })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageRow {
    pub entry_id: u16,
    pub package: Option<PackageLabel>,
    pub accepted: bool,
    pub legacy: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageDetail {
    pub request_id: Uuid,
    pub batch_id: Uuid,
    pub revision: u64,
    #[serde(deserialize_with = "catalog")]
    pub packages: Vec<PackageLabel>,
    #[serde(deserialize_with = "rows")]
    pub rows: Vec<PackageRow>,
}
impl PackageDetail {
    fn valid(&self) -> bool {
        !self.request_id.is_nil()
            && !self.batch_id.is_nil()
            && self.revision > 0
            && self.packages.len() <= MAX_PACKAGES
            && self.packages.iter().enumerate().all(|(i, p)| {
                p.valid()
                    && p.id <= self.revision
                    && !self.packages[..i].iter().any(|o| o.id == p.id)
            })
            && !self.rows.is_empty()
            && self.rows.len() <= MAX_BATCH_ENTRIES
            && self.rows.iter().enumerate().all(|(i, r)| {
                usize::from(r.entry_id) == i + 1
                    && (!r.legacy || (r.accepted && r.package.is_none()))
                    && r.package.as_ref().is_none_or(|p| {
                        p.valid()
                            && p.id <= self.revision
                            && (r.accepted || self.packages.contains(p))
                    })
            })
    }
    pub fn matches_batch(&self, b: &Batch) -> bool {
        self.valid()
            && b.projections_valid()
            && b.id == self.batch_id
            && b.revision == self.revision
            && self.rows.len() == b.entries.len()
            && self
                .rows
                .iter()
                .zip(&b.entries)
                .all(|(r, e)| r.entry_id == e.id && r.accepted == e.job_id.is_some())
    }
    /// When the editor has the original observation, verify the entire delta,
    /// including the frozen names on accepted rows and no-op revision behavior.
    pub fn confirms_edit(&self, before: &Self, cmd: &Command) -> bool {
        let Command::EditPackages {
            id,
            expected_revision,
            edit,
            ..
        } = cmd
        else {
            return false;
        };
        if !before.valid()
            || before.batch_id != *id
            || before.revision != *expected_revision
            || !self.matches_command(cmd)
        {
            return false;
        }
        let mut expected = before.clone();
        match edit {
            PackageEdit::Create { name } => {
                if expected.packages.len() == MAX_PACKAGES {
                    return false;
                }
                expected.packages.push(PackageLabel {
                    id: self.revision,
                    name: name.clone(),
                });
            }
            PackageEdit::Rename { id, name } => {
                let Some(p) = expected.packages.iter_mut().find(|p| p.id == *id) else {
                    return false;
                };
                p.name.clone_from(name);
                for r in &mut expected.rows {
                    if !r.accepted && r.package.as_ref().is_some_and(|p| p.id == *id) {
                        r.package = Some(p.clone());
                    }
                }
            }
            PackageEdit::Remove { id } => {
                let Some(i) = expected.packages.iter().position(|p| p.id == *id) else {
                    return false;
                };
                if expected
                    .rows
                    .iter()
                    .any(|r| !r.accepted && r.package.as_ref().is_some_and(|p| p.id == *id))
                {
                    return false;
                }
                expected.packages.remove(i);
            }
            PackageEdit::Assign { package, rows } => {
                let target = match package {
                    Some(id) => {
                        let Some(p) = expected.packages.iter().find(|p| p.id == *id) else {
                            return false;
                        };
                        Some(p.clone())
                    }
                    None => None,
                };
                for row in rows {
                    let Some(r) = expected.rows.get_mut(usize::from(*row) - 1) else {
                        return false;
                    };
                    if r.accepted {
                        return false;
                    }
                    r.package.clone_from(&target);
                }
            }
        }
        if expected.rows != before.rows || expected.packages != before.packages {
            let Some(next) = before.revision.checked_add(1) else {
                return false;
            };
            expected.revision = next;
        }
        expected.request_id = self.request_id;
        *self == expected
    }
    pub fn matches_command(&self, cmd: &Command) -> bool {
        let Some((req, id, rev, edit)) = coords(cmd) else {
            return false;
        };
        if !self.valid() || req != self.request_id || id != self.batch_id || rev == 0 {
            return false;
        }
        let changed = rev.checked_add(1) == Some(self.revision);
        if self.revision != rev && !changed {
            return false;
        }
        match edit {
            None => !changed,
            Some(e) if e.validate().is_err() => false,
            Some(PackageEdit::Create { name }) => {
                changed
                    && self
                        .packages
                        .iter()
                        .any(|p| p.id == self.revision && p.name == *name)
            }
            Some(PackageEdit::Remove { id }) => {
                changed && !self.packages.iter().any(|p| p.id == *id)
            }
            Some(PackageEdit::Rename { id, name }) => {
                self.packages.iter().any(|p| p.id == *id && p.name == *name)
            }
            Some(PackageEdit::Assign { package, rows }) => rows.iter().all(|id| {
                self.rows
                    .get(usize::from(*id) - 1)
                    .is_some_and(|r| !r.accepted && r.package.as_ref().map(|p| p.id) == *package)
            }),
        }
    }
}
fn coords(c: &Command) -> Option<(Uuid, Uuid, u64, Option<&PackageEdit>)> {
    match c {
        Command::InspectPackages {
            request_id,
            id,
            expected_revision,
        } => Some((*request_id, *id, *expected_revision, None)),
        Command::EditPackages {
            request_id,
            id,
            expected_revision,
            edit,
        } => Some((*request_id, *id, *expected_revision, Some(edit))),
        _ => None,
    }
}
pub fn validate_command(c: &Command) -> Result<(), Problem> {
    if let Some((request, id, rev, edit)) = coords(c) {
        if request.is_nil() || id.is_nil() || rev == 0 {
            return Err(invalid_request());
        }
        if let Some(e) = edit {
            e.validate()?;
        }
    } else if let Command::InspectBatchOrigin { request_id, id } = c
        && (request_id.is_nil() || id.is_nil())
    {
        return Err(invalid_request());
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageGroup {
    pub package: Option<PackageLabel>,
    pub legacy: bool,
    pub rows: Vec<u16>,
    pub selected: u16,
    pub pending: u16,
    pub accepted: u16,
    pub known_bytes: u128,
    pub unknown_sizes: u16,
}
impl PackageGroup {
    fn new(package: Option<PackageLabel>, legacy: bool) -> Self {
        Self {
            package,
            legacy,
            rows: Vec::new(),
            selected: 0,
            pending: 0,
            accepted: 0,
            known_bytes: 0,
            unknown_sizes: 0,
        }
    }
}
impl PackageDetail {
    /// A group is presentation only. Its visible order is never a submission order.
    pub fn groups(&self, b: &Batch) -> Option<Vec<PackageGroup>> {
        if !self.matches_batch(b) {
            return None;
        }
        let mut groups: Vec<_> = self
            .packages
            .iter()
            .map(|p| PackageGroup::new(Some(p.clone()), false))
            .collect();
        groups.push(PackageGroup::new(None, false));
        for (r, e) in self.rows.iter().zip(&b.entries) {
            let pos = groups
                .iter()
                .position(|g| g.package == r.package && g.legacy == r.legacy)
                .unwrap_or_else(|| {
                    groups.push(PackageGroup::new(r.package.clone(), r.legacy));
                    groups.len() - 1
                });
            let g = &mut groups[pos];
            g.rows.push(r.entry_id);
            g.selected += u16::from(e.selected);
            g.accepted += u16::from(r.accepted);
            g.pending += u16::from(!r.accepted);
            if e.selected && !r.accepted {
                match e.total {
                    Some(bytes) => g.known_bytes += u128::from(bytes),
                    None => g.unknown_sizes += 1,
                }
            }
        }
        Some(groups)
    }
}
fn invalid_request() -> Problem {
    Problem::new(
        "invalid_batch_edit",
        "La operación no identifica un lote o trabajo y su revisión",
        "Consulta el detalle antes de continuar",
    )
}
#[derive(Clone, Debug)]
pub struct PackageOutcome {
    pub request_id: Uuid,
    pub batch_id: Uuid,
    pub expected_revision: u64,
    pub sequence: u64,
    pub result: Result<PackageDetail, ControlFailure>,
}
impl PackageOutcome {
    pub fn from_reply(c: &Command, sequence: u64, reply: &Result<Reply, String>) -> Option<Self> {
        let (request_id, batch_id, expected_revision, edit) = coords(c)?;
        let result = match reply {
            Ok(Reply::Packages(d)) if d.matches_command(c) => Ok(d.clone()),
            Ok(Reply::Error(p)) => Err(ControlFailure::from_problem(
                p.clone(),
                edit.is_some()
                    && !matches!(
                        p.code.as_str(),
                        "package_invalid_name"
                            | "package_not_found"
                            | "package_invalid_rows"
                            | "package_capacity"
                            | "package_entry_accepted"
                            | "package_not_empty"
                            | "revision_conflict"
                            | "batch_not_found"
                            | "batch_removed"
                            | "invalid_batch_edit"
                            | "invalid_package_edit"
                            | "recovering"
                            | "metadata_limit"
                            | "storage_quota_exceeded"
                    ),
            )),
            Err(e) => Err(ControlFailure::local(e.clone(), edit.is_some())),
            _ => Err(ControlFailure::local(
                "Package receipt did not match the reviewed scope",
                edit.is_some(),
            )),
        };
        Some(Self {
            request_id,
            batch_id,
            expected_revision,
            sequence,
            result,
        })
    }
}
#[derive(Clone, Debug)]
pub struct OriginOutcome {
    pub request_id: Uuid,
    pub id: Uuid,
    pub sequence: u64,
    pub result: Result<JobOriginDetail, ControlFailure>,
}
impl OriginOutcome {
    pub fn from_reply(c: &Command, sequence: u64, reply: &Result<Reply, String>) -> Option<Self> {
        let Command::InspectBatchOrigin { request_id, id } = *c else {
            return None;
        };
        let result = match reply {
            Ok(Reply::BatchOrigin(d)) if d.matches(request_id, id) => Ok(d.clone()),
            Ok(Reply::Error(p)) => Err(ControlFailure::from_problem(p.clone(), false)),
            Err(e) => Err(ControlFailure::local(e.clone(), false)),
            _ => Err(ControlFailure::local(
                "Origin receipt did not match the inspected job",
                false,
            )),
        };
        Some(Self {
            request_id,
            id,
            sequence,
            result,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch::{BatchEntry, MAX_BATCH_ENTRIES};
    fn label(id: u64, name: &str) -> PackageLabel {
        PackageLabel {
            id,
            name: name.into(),
        }
    }
    fn detail(id: Uuid, request: Uuid) -> PackageDetail {
        let p = label(2, "folder");
        PackageDetail {
            request_id: request,
            batch_id: id,
            revision: 4,
            packages: vec![p.clone()],
            rows: vec![
                PackageRow {
                    entry_id: 1,
                    package: Some(p),
                    accepted: false,
                    legacy: false,
                },
                PackageRow {
                    entry_id: 2,
                    package: None,
                    accepted: true,
                    legacy: true,
                },
            ],
        }
    }
    fn batch(d: &PackageDetail) -> Batch {
        Batch {
            placement: None,
            directory_origin: Default::default(),
            id: d.batch_id,
            revision: d.revision,
            name: "draft".into(),
            directory: "out".into(),
            entries: d
                .rows
                .iter()
                .map(|r| BatchEntry {
                    metalink: None,
                    current_job: None,
                    retired_record: None,
                    placement: Default::default(),
                    directory_origin: Default::default(),
                    id: r.entry_id,
                    name: "x".into(),
                    source: "loopback".into(),
                    destination: "out/x".into(),
                    selected: true,
                    job_id: r.accepted.then(Uuid::new_v4),
                    problem: None,
                    duplicates: vec![],
                    total: None,
                })
                .collect(),
            last_submission: None,
        }
    }
    #[test]
    fn revision_identity_and_acceptance_guard_both_halves_of_the_join() {
        let id = Uuid::new_v4();
        let req = Uuid::new_v4();
        let d = detail(id, req);
        let b = batch(&d);
        let read = Command::InspectPackages {
            request_id: req,
            id,
            expected_revision: 4,
        };
        assert!(d.matches_command(&read) && d.matches_batch(&b));
        let mut wrong = b.clone();
        wrong.revision += 1;
        assert!(d.groups(&wrong).is_none());
        wrong = b.clone();
        wrong.entries[0].job_id = Some(Uuid::new_v4());
        assert!(d.groups(&wrong).is_none());
        let mut wrong = d.clone();
        wrong.rows.swap(0, 1);
        assert!(!wrong.matches_command(&read));
        wrong = d.clone();
        wrong.rows[0].package = Some(label(2, "renamed"));
        assert!(!wrong.matches_command(&read));
        let edit = Command::EditPackages {
            request_id: req,
            id,
            expected_revision: 3,
            edit: PackageEdit::Assign {
                package: Some(2),
                rows: vec![2],
            },
        };
        let result = PackageOutcome::from_reply(&edit, 7, &Ok(Reply::Packages(d))).unwrap();
        assert!(result.result.unwrap_err().indeterminate);
    }
    #[test]
    fn quota_refusal_is_final_but_missing_edit_receipt_is_uncertain() {
        let req = Uuid::new_v4();
        let id = Uuid::new_v4();
        let edit = Command::EditPackages {
            request_id: req,
            id,
            expected_revision: 1,
            edit: PackageEdit::Create { name: "x".into() },
        };
        let read = Command::InspectPackages {
            request_id: req,
            id,
            expected_revision: 1,
        };
        let refused = Ok(Reply::Error(Problem::new(
            "storage_quota_exceeded",
            "quota",
            "free space",
        )));
        let lost = Err("peer closed before receipt".into());
        let uncertain = |c, reply| {
            PackageOutcome::from_reply(c, 9, reply)
                .unwrap()
                .result
                .unwrap_err()
                .indeterminate
        };
        assert!(!uncertain(&edit, &refused));
        assert!(uncertain(&edit, &lost));
        assert!(!uncertain(&read, &lost));
    }
    #[test]
    fn historical_groups_include_empty_live_packages_and_exact_known_subtotal() {
        let mut d = detail(Uuid::new_v4(), Uuid::new_v4());
        d.packages.push(label(4, "empty"));
        d.rows.extend([
            PackageRow {
                entry_id: 3,
                package: Some(label(2, "former")),
                accepted: true,
                legacy: false,
            },
            PackageRow {
                entry_id: 4,
                package: None,
                accepted: false,
                legacy: false,
            },
            PackageRow {
                entry_id: 5,
                package: None,
                accepted: false,
                legacy: false,
            },
            PackageRow {
                entry_id: 6,
                package: None,
                accepted: false,
                legacy: false,
            },
            PackageRow {
                entry_id: 7,
                package: None,
                accepted: false,
                legacy: false,
            },
        ]);
        let mut b = batch(&d);
        b.entries[0].total = Some(0);
        b.entries[3].total = Some(u64::MAX);
        b.entries[4].total = Some(u64::MAX);
        b.entries[6].selected = false;
        let groups = d.groups(&b).unwrap();
        assert_eq!(groups[0].unknown_sizes, 0);
        assert!(groups[1].rows.is_empty());
        let none = groups
            .iter()
            .find(|g| g.package.is_none() && !g.legacy)
            .unwrap();
        assert_eq!(
            (
                none.selected,
                none.pending,
                none.known_bytes,
                none.unknown_sizes
            ),
            (3, 4, 2 * u128::from(u64::MAX), 1)
        );
        assert!(groups.iter().any(|g| g.legacy && g.rows == [2]));
        assert!(
            groups
                .iter()
                .any(|g| g.package == Some(label(2, "former")) && g.rows == [3])
        );
    }
    #[test]
    fn real_wire_receipt_bounds_and_escaped_label_envelope() {
        let oversized = PackageEdit::Create {
            name: "🦀".repeat(33),
        };
        assert!(
            serde_json::from_slice::<PackageEdit>(&serde_json::to_vec(&oversized).unwrap())
                .is_err()
        );
        let id = Uuid::new_v4();
        let req = Uuid::new_v4();
        let mut d = detail(id, req);
        d.revision = u64::MAX;
        d.packages = (0..MAX_PACKAGES)
            .map(|i| label(u64::MAX - i as u64, &"\"".repeat(128)))
            .collect();
        d.rows = (1..=MAX_BATCH_ENTRIES as u16)
            .map(|n| PackageRow {
                entry_id: n,
                package: Some(label(u64::MAX, &"\\".repeat(128))),
                accepted: true,
                legacy: false,
            })
            .collect();
        let read = Command::InspectPackages {
            request_id: req,
            id,
            expected_revision: u64::MAX,
        };
        assert!(d.matches_command(&read));
        let wire = serde_json::to_vec(&Reply::Packages(d.clone())).unwrap();
        eprintln!(
            "Packages with 16 labels, 128 captured rows: {} bytes",
            wire.len()
        );
        assert!(wire.len() < 65536);
        assert!(serde_json::from_slice::<Reply>(&wire).is_ok());
        d.rows.push(d.rows[0].clone());
        assert!(
            serde_json::from_slice::<Reply>(&serde_json::to_vec(&Reply::Packages(d)).unwrap())
                .is_err()
        );
        let edit = PackageEdit::Assign {
            package: None,
            rows: (1..=129).collect(),
        };
        assert!(
            serde_json::from_slice::<PackageEdit>(&serde_json::to_vec(&edit).unwrap()).is_err()
        );
        for bad in ["", " x", "x\n", "x\u{202e}y"] {
            assert!(!valid_name(bad));
        }
        for rows in [vec![], vec![0], vec![1, 1], vec![129]] {
            assert!(
                PackageEdit::Assign {
                    package: None,
                    rows
                }
                .validate()
                .is_err()
            );
        }
    }
    #[test]
    fn matching_target_is_not_proof_that_other_rows_or_history_were_preserved() {
        let id = Uuid::new_v4();
        let old = detail(id, Uuid::new_v4());
        let req = Uuid::new_v4();
        let cmd = Command::EditPackages {
            request_id: req,
            id,
            expected_revision: 4,
            edit: PackageEdit::Rename {
                id: 2,
                name: "new".into(),
            },
        };
        let mut d = old.clone();
        d.request_id = req;
        d.revision = 5;
        d.packages[0].name = "new".into();
        d.rows[0].package = Some(d.packages[0].clone());
        assert!(d.confirms_edit(&old, &cmd));
        d.rows[1].legacy = false;
        d.rows[1].package = d.rows[0].package.clone();
        assert!(d.matches_command(&cmd));
        assert!(!d.confirms_edit(&old, &cmd));
        let noop = Command::EditPackages {
            request_id: req,
            id,
            expected_revision: 4,
            edit: PackageEdit::Assign {
                package: Some(2),
                rows: vec![1],
            },
        };
        let mut same = old.clone();
        same.request_id = req;
        assert!(same.confirms_edit(&old, &noop));
        same.revision += 1;
        assert!(!same.confirms_edit(&old, &noop));
    }
}
