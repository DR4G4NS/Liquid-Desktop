//! Queue option resolution and weighted, non-preemptive admission.
use crate::store::CatalogCandidate;
#[cfg(test)]
use crate::store::StoredJob;
use liquid_protocol::queues::QueueSelection;
use liquid_protocol::{
    Problem, TransferPolicy, Uuid,
    queues::{OptionOrigin, Priority, Queue, QueueAddOptions, QueueDestination, QueuePlacement},
};

pub(crate) fn resolve_policy(
    queue: &Queue,
    selection: QueueSelection,
    requested: Option<&TransferPolicy>,
) -> Result<(TransferPolicy, OptionOrigin), Problem> {
    if selection.queue_id != queue.id {
        return Err(missing());
    }
    if selection.expected_revision != queue.revision {
        return Err(conflict());
    }
    let policy = requested
        .cloned()
        .unwrap_or_else(|| queue.effective_policy());
    policy.validate()?;
    let origin = if requested.is_some() {
        OptionOrigin::Explicit
    } else {
        queue.policy_origin()
    };
    Ok((policy, origin))
}
#[cfg(test)]
use liquid_protocol::JobState;
#[cfg(test)]
use std::collections::HashSet;
use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

pub(crate) fn missing() -> Problem {
    Problem::new(
        "queue_not_found",
        "La cola no está disponible",
        "Actualiza Colas y elige una cola existente; el trabajo se conserva",
    )
}
pub(crate) fn conflict() -> Problem {
    Problem::new(
        "revision_conflict",
        "La configuración de cola cambió",
        "Actualiza Colas y revisa los valores antes de confirmar",
    )
}
pub(crate) fn resolve(
    queue: &Queue,
    options: &QueueAddOptions,
    order: u64,
) -> Result<(PathBuf, TransferPolicy, QueuePlacement), Problem> {
    if options.selection.queue_id != queue.id {
        return Err(missing());
    }
    if options.selection.expected_revision != queue.revision {
        return Err(conflict());
    }
    let (destination, directory_origin) = match &options.destination {
        QueueDestination::Explicit { path } => (path.clone(), OptionOrigin::Explicit),
        QueueDestination::Inherited { name } => {
            let mut parts = Path::new(name).components();
            if name.is_empty()
                || name.len() > 255
                || name.contains(['/', '\\'])
                || !matches!(parts.next(), Some(Component::Normal(_)))
                || parts.next().is_some()
            {
                return Err(Problem::new(
                    "invalid_inherited_name",
                    "El nombre heredado debe ser un archivo simple",
                    "Escribe sólo un nombre, sin carpetas, rutas absolutas ni ..",
                ));
            }
            let directory = queue.config.directory.as_ref().ok_or_else(|| {
                Problem::new(
                    "queue_directory_missing",
                    "La cola no tiene carpeta predeterminada",
                    "Configura su carpeta o elige un destino explícito",
                )
            })?;
            (
                directory.join(name),
                OptionOrigin::Queue {
                    id: queue.id,
                    revision: queue.revision,
                },
            )
        }
    };
    let (policy, policy_origin) =
        resolve_policy(queue, options.selection, options.policy_override.as_ref())?;
    let placement = QueuePlacement {
        policy_origins: None,
        queue_id: queue.id,
        priority: options.priority,
        order,
        policy_origin,
        directory_origin,
    };
    Ok((destination, policy, placement))
}

pub(crate) fn destination(
    requested: &QueueDestination,
    resolved: &liquid_protocol::options::ResolvedOptions,
) -> Result<(PathBuf, OptionOrigin), Problem> {
    match requested {
        QueueDestination::Explicit { path } => Ok((path.clone(), OptionOrigin::Explicit)),
        QueueDestination::Inherited { name } => {
            let mut parts = Path::new(name).components();
            if name.is_empty()
                || name.len() > 255
                || name.contains(['/', '\\'])
                || !matches!(parts.next(), Some(Component::Normal(_)))
                || parts.next().is_some()
            {
                return Err(Problem::new(
                    "invalid_inherited_name",
                    "El nombre heredado debe ser un archivo simple",
                    "Escribe sólo un nombre sin carpetas ni ..",
                ));
            }
            let directory = resolved.directory.as_ref().ok_or_else(|| {
                Problem::new(
                    "queue_directory_missing",
                    "La configuración heredada no tiene carpeta",
                    "Configura una carpeta o elige un destino explícito",
                )
            })?;
            Ok((directory.join(name), resolved.directory_origin))
        }
    }
}

#[derive(Default)]
pub(crate) struct Admission {
    queues: HashMap<Uuid, i64>,
    priorities: HashMap<(Uuid, Priority), i64>,
}
impl Admission {
    /// The store supplies at most one inactive Queued head per queue/priority.
    /// Owner counts include transfer/publication pins through their barriers;
    /// reducing a limit only prevents admission and never changes those owners.
    pub fn next_indexed(
        &mut self,
        queues: &[Queue],
        heads: &[CatalogCandidate],
        owners: &HashMap<Uuid, usize>,
    ) -> Option<Uuid> {
        if queues.len() > liquid_protocol::queues::MAX_QUEUES
            || heads.len() > liquid_protocol::queues::MAX_QUEUES * 3
        {
            return None;
        }
        self.queues
            .retain(|id, _| queues.iter().any(|queue| queue.id == *id));
        self.priorities
            .retain(|(id, _), _| queues.iter().any(|queue| queue.id == *id));
        let eligible: Vec<_> = queues
            .iter()
            .filter(|queue| {
                owners.get(&queue.id).copied().unwrap_or(0) < usize::from(queue.config.active_jobs)
                    && heads.iter().any(|head| head.queue_id == queue.id)
            })
            .collect();
        for (id, credit) in &mut self.queues {
            if !eligible.iter().any(|queue| queue.id == *id) {
                *credit = 0;
            }
        }
        for ((id, _), credit) in &mut self.priorities {
            if !eligible.iter().any(|queue| queue.id == *id) {
                *credit = 0;
            }
        }
        let mut selected = None;
        let mut total = 0;
        let mut largest = i64::MIN;
        // Queue order remains the tie-break from the original admission policy.
        for queue in &eligible {
            let weight = queue.config.priority.weight();
            total += weight;
            let credit = self.queues.entry(queue.id).or_default();
            *credit += weight;
            if *credit > largest {
                largest = *credit;
                selected = Some(*queue);
            }
        }
        let queue = selected?;
        *self.queues.get_mut(&queue.id)? -= total;
        let mut priority = None;
        let mut total = 0;
        let mut largest = i64::MIN;
        for level in [Priority::Low, Priority::Normal, Priority::High] {
            let credit = self.priorities.entry((queue.id, level)).or_default();
            if !heads
                .iter()
                .any(|head| head.queue_id == queue.id && head.priority == level)
            {
                *credit = 0;
                continue;
            }
            *credit += level.weight();
            total += level.weight();
            if *credit > largest {
                largest = *credit;
                priority = Some(level);
            }
        }
        let priority = priority?;
        *self.priorities.get_mut(&(queue.id, priority))? -= total;
        heads
            .iter()
            .filter(|head| head.queue_id == queue.id && head.priority == priority)
            .min_by_key(|head| (head.enqueue_order, head.ordinal, head.id))
            .map(|head| head.id)
    }

    /// Compatibility fixture adapter only. Production admission never builds a
    /// candidate set from the complete StoredJob catalog.
    #[cfg(test)]
    pub fn next(
        &mut self,
        queues: &[Queue],
        records: &[StoredJob],
        active: &HashSet<Uuid>,
    ) -> Option<Uuid> {
        let mut owners = HashMap::<Uuid, usize>::new();
        let mut heads = Vec::<CatalogCandidate>::new();
        for (index, record) in records.iter().enumerate() {
            if active.contains(&record.job.id) {
                *owners.entry(record.job.placement.queue_id).or_default() += 1;
                continue;
            }
            if record.job.state != JobState::Queued {
                continue;
            }
            let head = CatalogCandidate {
                id: record.job.id,
                ordinal: u64::try_from(index).ok()?.checked_add(1)?,
                revision: record.job.revision,
                generation: record.job.generation,
                queue_id: record.job.placement.queue_id,
                priority: record.job.placement.priority,
                enqueue_order: record.job.placement.order,
            };
            if let Some(old) = heads
                .iter_mut()
                .find(|old| old.queue_id == head.queue_id && old.priority == head.priority)
            {
                if (head.enqueue_order, head.ordinal, head.id)
                    < (old.enqueue_order, old.ordinal, old.id)
                {
                    *old = head;
                }
            } else {
                heads.push(head);
            }
        }
        self.next_indexed(queues, &heads, &owners)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_protocol::{Job, TransferMetrics, Verification};

    fn record(queue: Uuid, priority: Priority, order: u64) -> StoredJob {
        StoredJob {
            renewal_binding: None,
            batch_origin: None,
            mirrors: vec![],
            mirror_index: 0,
            publication: None,
            checkpoint: None,
            resume_pending: false,
            attempts: vec![],
            representation: None,
            job: Job {
                placement: QueuePlacement {
                    queue_id: queue,
                    priority,
                    order,
                    ..Default::default()
                },
                mirror_origins: vec![],
                policy: TransferPolicy::default(),
                metrics: TransferMetrics::default(),
                expected_sha256: None,
                verification: Verification::NotRequested,
                durable_bytes: 0,
                resumable: false,
                id: Uuid::new_v4(),
                revision: 1,
                generation: 0,
                name: "fixture.bin".into(),
                source: "http://example.test".into(),
                destination: PathBuf::from("fixture.bin"),
                state: JobState::Queued,
                received: 0,
                total: None,
                local_sha256: None,
                problem: None,
            },
            url: "http://example.test/fixture".into(),
            temporary: PathBuf::from("fixture.part"),
        }
    }
    #[test]
    fn weighted_queues_and_priorities_do_not_starve_continuously_eligible_work() {
        let mut low = Queue::general();
        low.config.priority = Priority::Low;
        let mut high = low.clone();
        high.id = Uuid::new_v4();
        high.config.priority = Priority::High;
        let queues = vec![low.clone(), high.clone()];
        let records = vec![
            record(low.id, Priority::Normal, 1),
            record(high.id, Priority::Normal, 2),
        ];
        let mut planner = Admission::default();
        let mut counts = [0; 2];
        let mut last_low = 0;
        for turn in 0..100 {
            let id = planner.next(&queues, &records, &HashSet::new()).unwrap();
            let index = usize::from(id == records[1].job.id);
            counts[index] += 1;
            if index == 0 {
                assert!(turn - last_low <= 5);
                last_low = turn;
            }
        }
        assert_eq!(counts, [20, 80]);
        let records = vec![
            record(low.id, Priority::Low, 1),
            record(low.id, Priority::Normal, 2),
            record(low.id, Priority::High, 3),
        ];
        let mut counts = [0; 3];
        for _ in 0..70 {
            let id = planner
                .next(std::slice::from_ref(&low), &records, &HashSet::new())
                .unwrap();
            counts[records.iter().position(|r| r.job.id == id).unwrap()] += 1;
        }
        assert_eq!(counts, [10, 20, 40]);
    }
    #[test]
    fn full_queue_is_skipped_and_fifo_is_stable_without_preemption() {
        let mut first = Queue::general();
        first.config.active_jobs = 1;
        let mut second = first.clone();
        second.id = Uuid::new_v4();
        let mut records = vec![
            record(first.id, Priority::Normal, 1),
            record(first.id, Priority::Normal, 2),
            record(second.id, Priority::Normal, 3),
        ];
        let mut planner = Admission::default();
        assert_eq!(
            planner.next(&[first.clone()], &records, &HashSet::new()),
            Some(records[0].job.id)
        );
        records[0].job.state = JobState::Pausing;
        let owners = HashSet::from([records[0].job.id]);
        assert_eq!(
            planner.next(&[first.clone(), second], &records, &owners),
            Some(records[2].job.id)
        );
        assert_eq!(planner.next(&[first.clone()], &records, &owners), None);
        records[0].job.state = JobState::Held;
        assert_eq!(
            planner.next(&[first], &records, &HashSet::new()),
            Some(records[1].job.id)
        );
    }
    fn head(record: &StoredJob, ordinal: u64) -> CatalogCandidate {
        CatalogCandidate {
            id: record.job.id,
            ordinal,
            revision: record.job.revision,
            generation: record.job.generation,
            queue_id: record.job.placement.queue_id,
            priority: record.job.placement.priority,
            enqueue_order: record.job.placement.order,
        }
    }
    #[test]
    fn indexed_and_vector_admission_keep_weighted_trace_and_durable_fifo() {
        // Continuously eligible metadata fixtures exercise policy, not transfer
        // throughput. Every group has an earlier FIFO with a larger UUID.
        let priorities = [Priority::Low, Priority::Normal, Priority::High];
        let mut queues = Vec::new();
        let mut records = Vec::new();
        let mut heads = Vec::new();
        let mut groups = HashMap::new();
        for (queue_index, queue_priority) in priorities.into_iter().enumerate() {
            let mut queue = Queue::general();
            queue.id = Uuid::from_u128(100 + u128::try_from(queue_index).unwrap());
            queue.config.priority = queue_priority;
            for (priority_index, priority) in priorities.into_iter().enumerate() {
                let group = queue_index * 3 + priority_index;
                let base = 1000 + u128::try_from(group).unwrap() * 16;
                let mut later = record(queue.id, priority, 9);
                later.job.id = Uuid::from_u128(base + 13);
                let mut first = record(queue.id, priority, 3);
                first.job.id = Uuid::from_u128(base + 9);
                let mut tied = record(queue.id, priority, 3);
                tied.job.id = Uuid::from_u128(base + 1);
                let ordinal = u64::try_from(records.len()).unwrap() + 2;
                heads.push(head(&first, ordinal));
                groups.insert(first.job.id, (queue_index, priority_index));
                records.extend([later, first, tied]);
            }
            queues.push(queue);
        }
        heads.reverse(); // The candidate response order cannot change policy.
        let mut indexed = Admission::default();
        let mut legacy = Admission::default();
        let mut counts = [[0; 3]; 3];
        for _ in 0..490 {
            let actual = indexed
                .next_indexed(&queues, &heads, &HashMap::new())
                .unwrap();
            assert_eq!(
                Some(actual),
                legacy.next(&queues, &records, &HashSet::new())
            );
            let (queue, priority) = groups[&actual];
            counts[queue][priority] += 1;
        }
        assert_eq!(counts, [[10, 20, 40], [20, 40, 80], [40, 80, 160]]);
        assert_eq!(indexed.queues, legacy.queues);
        assert_eq!(indexed.priorities, legacy.priorities);

        let queue = Queue::general();
        let mut a = record(queue.id, Priority::Normal, 7);
        a.job.id = Uuid::from_u128(900);
        let mut b = record(queue.id, Priority::Normal, 7);
        b.job.id = Uuid::from_u128(1);
        let c = record(queue.id, Priority::Normal, 4);
        let mut fifo = Admission::default();
        assert_eq!(
            fifo.next_indexed(
                std::slice::from_ref(&queue),
                &[head(&b, 11), head(&a, 10), head(&c, 12)],
                &HashMap::new()
            ),
            Some(c.job.id)
        );
        assert_eq!(
            fifo.next_indexed(
                std::slice::from_ref(&queue),
                &[head(&b, 11), head(&a, 10)],
                &HashMap::new()
            ),
            Some(a.job.id)
        );
        // Ordinals are unique in SQLite; UUID still gives a deterministic last
        // tie-break for malformed equal-ordinal descriptors in this fixture.
        assert_eq!(
            fifo.next_indexed(&[queue], &[head(&a, 10), head(&b, 10)], &HashMap::new()),
            Some(b.job.id)
        );
    }
    #[test]
    fn lowering_an_indexed_queue_limit_keeps_all_pins_until_their_barriers_drain() {
        let mut first = Queue::general();
        first.config.priority = Priority::High;
        first.config.active_jobs = 3;
        let mut second = first.clone();
        second.id = Uuid::new_v4();
        second.config.priority = Priority::Low;
        second.config.active_jobs = 1;
        let mut records = vec![
            record(first.id, Priority::Normal, 0),
            record(first.id, Priority::Normal, 1),
            record(first.id, Priority::Normal, 2),
            record(first.id, Priority::Normal, 3),
            record(first.id, Priority::Normal, 4),
            record(second.id, Priority::Normal, 5),
        ];
        for (record, state) in records[..3].iter_mut().zip([
            JobState::Pausing,
            JobState::Cancelling,
            JobState::Finalizing,
        ]) {
            record.job.state = state;
            record.job.generation = 7;
        }
        let mut active: HashSet<_> = records[..3].iter().map(|record| record.job.id).collect();
        let mut owners = HashMap::from([(first.id, 3usize)]);
        let heads = vec![head(&records[3], 4), head(&records[5], 6)];
        let mut indexed = Admission::default();
        let mut legacy = Admission::default();
        for count in [3usize, 2, 1] {
            first.config.active_jobs = 1;
            owners.insert(first.id, count);
            let queues = [first.clone(), second.clone()];
            let before = owners.clone();
            assert_eq!(
                indexed.next_indexed(&queues, &heads, &owners),
                Some(records[5].job.id)
            );
            assert_eq!(
                legacy.next(&queues, &records, &active),
                Some(records[5].job.id)
            );
            assert_eq!(owners, before);
            assert_eq!(active.len(), count);
            assert!(records[..3].iter().all(|record| record.job.generation == 7));
            let released = records[count - 1].job.id;
            active.remove(&released);
        }
        owners.insert(first.id, 0);
        for record in &mut records[..3] {
            record.job.state = JobState::Paused;
        }
        let queues = [first.clone(), second.clone()];
        assert_eq!(
            indexed.next_indexed(&queues, &heads, &owners),
            Some(records[3].job.id)
        );
        assert_eq!(
            legacy.next(&queues, &records, &active),
            Some(records[3].job.id)
        );
        // The actor pins that candidate and asks for the following inactive
        // head; admission cannot free a pin just because another head exists.
        owners.insert(first.id, 1);
        active.insert(records[3].job.id);
        let next_heads = [head(&records[4], 5), head(&records[5], 6)];
        let before = owners.clone();
        assert_eq!(
            indexed.next_indexed(&queues, &next_heads, &owners),
            Some(records[5].job.id)
        );
        assert_eq!(
            legacy.next(&queues, &records, &active),
            Some(records[5].job.id)
        );
        assert_eq!(owners, before);
        assert!(active.contains(&records[3].job.id));
        active.remove(&records[3].job.id);
        records[3].job.state = JobState::Paused;
        owners.insert(first.id, 0);
        assert_eq!(
            indexed.next_indexed(&queues, &next_heads, &owners),
            Some(records[4].job.id)
        );
        assert_eq!(
            legacy.next(&queues, &records, &active),
            Some(records[4].job.id)
        );
    }
    #[test]
    fn inheritance_preserves_snapshot_sources_and_rejects_traversal_or_stale_configuration() {
        let mut queue = Queue::general();
        queue.config.directory = Some(std::env::temp_dir());
        queue.config.policy = Some(TransferPolicy {
            max_streams: 3,
            ..Default::default()
        });
        let mut options = QueueAddOptions {
            fields: None,
            configuration_stamp: None,
            selection: queue.selection(),
            priority: Priority::Low,
            destination: QueueDestination::Inherited {
                name: "sample.bin".into(),
            },
            policy_override: None,
        };
        let (path, policy, placement) = resolve(&queue, &options, 5).unwrap();
        assert_eq!(path, std::env::temp_dir().join("sample.bin"));
        assert_eq!(policy.max_streams, 3);
        assert_eq!(placement.policy_origin, queue.policy_origin());
        assert_eq!(placement.directory_origin, queue.policy_origin());
        for name in ["..", ".", "a/b", "a\\b", ""] {
            options.destination = QueueDestination::Inherited { name: name.into() };
            assert!(resolve(&queue, &options, 1).is_err());
        }
        queue.revision += 1;
        assert_eq!(
            resolve(&queue, &options, 1).unwrap_err().code,
            "revision_conflict"
        );
        assert_eq!(policy.max_streams, 3); // Applied values never follow a later edit.
    }
}
