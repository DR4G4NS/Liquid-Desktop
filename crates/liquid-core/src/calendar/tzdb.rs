//! Fixed, explicit TZif provider. Never falls back to host settings or UTC.
mod index;

use jiff::tz::TimeZone;
use liquid_protocol::Problem;

pub(super) const VERSION: &str = "2026f";
pub(super) const DATA_SHA: &str =
    "9099e563f4090ac4b9a2dea8d7268d5322bce3bd724b6d6090e30bbbf217645f";
const DATA: &[u8] = include_bytes!("tzdb/data.bin");

pub(super) fn zone(name: &str) -> Result<TimeZone, Problem> {
    let position = (name.len() <= 64)
        .then(|| index::ZONES.binary_search_by(|(known, _, _)| known.cmp(&name)))
        .and_then(Result::ok)
        .ok_or_else(|| {
            Problem::new(
                "schedule_zone_unknown",
                "La zona no existe en los datos IANA fijados por Liquid",
                "Elige un nombre IANA exacto, como America/Mexico_City; no se usará un offset alternativo",
            )
        })?;
    let (_, offset, length) = index::ZONES[position];
    let invalid = || {
        Problem::new(
            "schedule_tzdb_invalid",
            "Los datos horarios integrados no pueden interpretarse",
            "Conserva el borrador y comprueba la instalación y la versión de Liquid antes de activar el horario",
        )
    };
    let bytes = DATA.get(offset..offset + length).ok_or_else(invalid)?;
    TimeZone::tzif(name, bytes).map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;

    #[test]
    fn embedded_data_has_fixed_provenance_and_every_named_zone_parses() {
        let digest: String = Sha256::digest(DATA)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(digest, DATA_SHA);
        assert_eq!(DATA.len(), 207_069);
        assert_eq!(VERSION, "2026f");
        assert_eq!(index::ZONES.len(), 598);
        assert!(index::ZONES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let mut ranges = BTreeSet::new();
        for &(name, offset, length) in &index::ZONES {
            assert!(name.len() <= 64);
            assert!(length <= 65_536);
            assert!(DATA.get(offset..offset + length).is_some());
            zone(name).unwrap();
            ranges.insert((offset, length));
        }
        assert_eq!(ranges.len(), 345);
        let mut cursor = 0;
        for (offset, length) in ranges {
            assert_eq!(offset, cursor);
            cursor += length;
        }
        assert_eq!(cursor, DATA.len());
    }

    #[test]
    fn unknown_names_and_case_do_not_silently_fall_back() {
        for name in [
            "",
            "america/Havana",
            "../UTC",
            "Not/AZone",
            "/UTC",
            "UTC+01:00",
        ] {
            assert_eq!(zone(name).unwrap_err().code, "schedule_zone_unknown");
        }
        zone("UTC").unwrap();
        zone("Etc/GMT+5").unwrap();
    }
}
