//! Labels and acceptance history are presentation, never a command scope.
use crate::{Arg, Locale, batch_duplicate, batch_problem_detail, display_value, format, text};
use liquid_protocol::{
    Problem,
    batch::Batch,
    packages::{JobOriginDetail, PackageDetail, PackageGroup, PackageLabel, PackageRow},
};

pub fn package_label(locale: Locale, label: &PackageLabel) -> String {
    format(
        locale,
        "links-package-label",
        &[
            ("id", Arg::Text(&label.id.to_string())),
            ("name", Arg::Message(&display_value(&label.name))),
        ],
    )
}
pub fn package_row(locale: Locale, row: &PackageRow) -> String {
    let label = if row.legacy {
        text(locale, "links-package-legacy")
    } else {
        row.package.as_ref().map_or_else(
            || text(locale, "links-package-none"),
            |p| package_label(locale, p),
        )
    };
    format(
        locale,
        if row.accepted {
            "links-package-row-accepted"
        } else {
            "links-package-row-pending"
        },
        &[
            ("row", Arg::Number(row.entry_id)),
            ("label", Arg::Message(&label)),
        ],
    )
}
pub fn package_problem(locale: Locale, problem: &Problem) -> String {
    batch_problem_detail(locale, problem)
}
pub fn package_origin(locale: Locale, detail: &JobOriginDetail) -> String {
    match &detail.origin {
        None => format(
            locale,
            "links-package-no-origin",
            &[("id", Arg::Text(&detail.id.to_string()))],
        ),
        Some(origin) => format(
            locale,
            "links-package-origin",
            &[
                ("id", Arg::Text(&detail.id.to_string())),
                ("batch", Arg::Text(&origin.batch_id.to_string())),
                ("row", Arg::Number(origin.entry_id)),
                (
                    "label",
                    Arg::Message(&origin.package.as_ref().map_or_else(
                        || text(locale, "links-package-none"),
                        |p| package_label(locale, p),
                    )),
                ),
            ],
        ),
    }
}
pub fn package_detail_lines(locale: Locale, detail: &PackageDetail) -> Vec<String> {
    let mut lines = vec![format(
        locale,
        "links-package-heading",
        &[
            ("batch", Arg::Text(&detail.batch_id.to_string())),
            ("revision", Arg::Text(&detail.revision.to_string())),
        ],
    )];
    lines.extend(detail.packages.iter().map(|p| package_label(locale, p)));
    lines.extend(detail.rows.iter().map(|r| package_row(locale, r)));
    lines
}
pub fn package_group_summary(locale: Locale, group: &PackageGroup) -> String {
    let label = if group.legacy {
        text(locale, "links-package-legacy")
    } else {
        group.package.as_ref().map_or_else(
            || text(locale, "links-package-none"),
            |p| package_label(locale, p),
        )
    };
    let counts = format(
        locale,
        "links-package-group",
        &[
            ("label", Arg::Message(&label)),
            ("selected", Arg::Number(group.selected)),
            ("pending", Arg::Number(group.pending)),
            ("accepted", Arg::Number(group.accepted)),
        ],
    );
    let space = format(
        locale,
        "links-package-space",
        &[
            ("bytes", Arg::Text(&group.known_bytes.to_string())),
            ("unknown", Arg::Number(group.unknown_sizes)),
        ],
    );
    format!("{counts}\n{space}")
}
pub fn package_group_lines(
    locale: Locale,
    batch: &Batch,
    detail: &PackageDetail,
) -> Option<Vec<String>> {
    let groups = detail.groups(batch)?;
    let mut lines = vec![
        format(
            locale,
            "links-package-heading",
            &[
                ("batch", Arg::Text(&batch.id.to_string())),
                ("revision", Arg::Text(&batch.revision.to_string())),
            ],
        ),
        format(
            locale,
            "links-package-all-selected",
            &[(
                "count",
                Arg::Number(groups.iter().map(|g| g.selected).sum()),
            )],
        ),
    ];
    for group in groups {
        lines.push(package_group_summary(locale, &group));
        for id in group.rows {
            let idx = usize::from(id).checked_sub(1)?;
            let row = batch.entries.get(idx)?;
            lines.push(package_row(locale, detail.rows.get(idx)?));
            lines.push(format(
                locale,
                "links-cli-entry",
                &[
                    ("id", Arg::Number(id)),
                    ("selected", Arg::Text(if row.selected { "x" } else { " " })),
                    ("name", Arg::Message(&display_value(&row.name))),
                    ("source", Arg::Message(&display_value(&row.source))),
                ],
            ));
            lines.push(format(
                locale,
                if row.job_id.is_some() {
                    "links-cli-capture-path"
                } else {
                    "links-cli-pending-path"
                },
                &[(
                    "path",
                    Arg::Message(&display_value(&row.destination.to_string_lossy())),
                )],
            ));
            lines.extend(row.duplicates.iter().map(|d| batch_duplicate(locale, d)));
            if let Some(p) = &row.problem {
                lines.push(package_problem(locale, p));
            }
        }
    }
    Some(lines)
}
#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{Uuid, packages::BatchOrigin};
    #[test]
    fn readable_sizes_distinguish_a_complete_total_from_a_known_subtotal() {
        for (
            loc,
            complete,
            subtotal,
            unknown,
            missing_one,
            missing_two,
            observed,
            received,
            total,
        ) in [
            (
                Locale::En,
                "Total bytes:",
                "Known subtotal in bytes:",
                "Total unknown",
                "Unknown sizes: 1",
                "Unknown sizes: 2",
                "Observed size in bytes:",
                "Received bytes:",
                "Total in bytes:",
            ),
            (
                Locale::Es,
                "Total en bytes:",
                "Subtotal conocido en bytes:",
                "Total desconocido",
                "Tamaños desconocidos: 1",
                "Tamaños desconocidos: 2",
                "Tamaño observado en bytes:",
                "Bytes recibidos:",
                "Total en bytes:",
            ),
        ] {
            let visible = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
            let mut group = PackageGroup {
                package: None,
                legacy: false,
                rows: vec![1, 2, 3],
                selected: 3,
                pending: 3,
                accepted: 0,
                known_bytes: 0,
                unknown_sizes: 0,
            };
            for (known, unknown_sizes) in [(1, 1), (0, 0), (0, 1), (u128::from(u64::MAX) + 1, 2)] {
                group.known_bytes = known;
                group.unknown_sizes = unknown_sizes;
                let shown = visible(package_group_summary(loc, &group));
                if unknown_sizes == 0 {
                    assert!(
                        shown.contains(&format!("{complete} {known}")) && !shown.contains(unknown),
                        "{shown}"
                    );
                } else {
                    assert!(
                        shown.contains(&format!("{subtotal} {known}")) && shown.contains(unknown),
                        "{shown}"
                    );
                    assert!(
                        shown.contains(if unknown_sizes == 1 {
                            missing_one
                        } else {
                            missing_two
                        }),
                        "{shown}"
                    );
                }
            }
            let size = visible(format(loc, "links-cli-size", &[("bytes", Arg::Text("1"))]));
            assert_eq!(size, format!("{observed} 1"));
            let unavailable = text(loc, "library-tui-unknown");
            let history = visible(format(
                loc,
                "library-tui-bytes",
                &[
                    ("received", Arg::Text("1")),
                    ("total", Arg::Message(&unavailable)),
                ],
            ));
            assert!(
                history.contains(&format!("{received} 1"))
                    && history.contains(&format!("{total} {unavailable}")),
                "{history}"
            );
        }
    }
    #[test]
    fn package_text_distinguishes_unrecorded_known_absence_and_exact_large_values() {
        let id = Uuid::from_u128(42);
        let legacy = PackageRow {
            entry_id: 1,
            package: None,
            accepted: true,
            legacy: true,
        };
        let known_none = PackageRow {
            legacy: false,
            ..legacy.clone()
        };
        let label = PackageLabel {
            id: u64::MAX,
            name: "Fotos ñ".into(),
        };
        let group = PackageGroup {
            package: Some(label.clone()),
            legacy: false,
            rows: vec![1, 2, 3],
            selected: 3,
            pending: 2,
            accepted: 1,
            known_bytes: u128::from(u64::MAX) + 1,
            unknown_sizes: 1,
        };
        for (loc, none, unknown, known_bytes) in [
            (
                Locale::Es,
                "Sin paquete",
                "no registrado",
                "Subtotal conocido en bytes",
            ),
            (
                Locale::En,
                "No package",
                "not recorded",
                "Known subtotal in bytes",
            ),
        ] {
            assert!(package_row(loc, &legacy).contains(unknown));
            assert!(package_row(loc, &known_none).contains(none));
            let summary = package_group_summary(loc, &group);
            for part in [
                "18446744073709551616",
                "18446744073709551615",
                "Fotos ñ",
                known_bytes,
            ] {
                assert!(summary.contains(part), "{summary}");
            }
            let mut origin = JobOriginDetail {
                id,
                request_id: Uuid::new_v4(),
                origin: None,
            };
            assert!(!package_origin(loc, &origin).contains(none));
            origin.origin = Some(BatchOrigin {
                batch_id: Uuid::from_u128(43),
                entry_id: 2,
                package: None,
            });
            assert!(package_origin(loc, &origin).contains(none));
            let p = Problem::new("package_not_empty", "public message", "public action");
            for part in [&p.code, &p.action, &p.message] {
                assert!(package_problem(loc, &p).contains(part));
            }
        }
    }
}
