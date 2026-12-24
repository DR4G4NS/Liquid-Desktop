//! Point reads and bounded batch references. No actor cache or artifact I/O.
use super::*;

pub(super) fn validate_references(ids: &[Uuid]) -> Result<(), Problem> {
    // Validate the input length before deduplication/allocation and before it
    // enters the worker queue, not only the number of distinct UUIDs.
    if ids.len() > MAX_BATCH_ENTRIES {
        return Err(Problem::new(
            "invalid_batch_references",
            "La consulta excede128 referencias de lote",
            "Recarga un lote de hasta128 entradas; no combines referencias de varios lotes",
        ));
    }
    Ok(())
}

pub(super) fn retained_job(
    connection: &mut Connection,
    id: Uuid,
) -> Result<Option<RetainedJob>, Problem> {
    // library::retained reads the receipt and Job anchor. A read transaction
    // keeps both observations in the same SQLite snapshot.
    let tx = connection.transaction().map_err(|_| store_error())?;
    let result = job_pages::retained(&tx, id)?;
    tx.commit().map_err(|_| store_error())?;
    Ok(result)
}

pub(super) fn batch_references(
    connection: &mut Connection,
    ids: Vec<Uuid>,
) -> Result<Vec<RetainedJob>, Problem> {
    // Defense in depth for every dispatch path, including a future internal
    // caller which does not use Store::batch_references.
    validate_references(&ids)?;
    let mut seen = std::collections::HashSet::with_capacity(ids.len());
    let mut records = Vec::with_capacity(ids.len());
    let mut private_bytes = 0;
    let tx = connection.transaction().map_err(|_| store_error())?;
    for id in ids {
        if !seen.insert(id) {
            continue;
        }
        if let Some(bytes) = library::raw_job_bytes(&tx, id)?
            && !metadata::take_private_bytes(&mut private_bytes, bytes)?
        {
            return Err(metadata::limit_error());
        }
        let record = job_pages::retained(&tx, id)?.ok_or_else(|| {
            Problem::new(
                "batch_reference_missing",
                &format!("No existe el registro aceptado {id} del lote"),
                "Conserva el lote y sus claves; comprueba el perfil y restaura su estado antes de reintentar. No vuelvas a aceptar la entrada como nueva",
            )
        })?;
        records.push(record);
    }
    tx.commit().map_err(|_| store_error())?;
    Ok(records)
}
