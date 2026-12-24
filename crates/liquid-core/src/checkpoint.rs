//! Internal control messages from the bounded disk worker to the job authority.
use crate::{
    block_ledger::BlockRecord, file_identity::LocalFileIdentity,
    representation::ObservedRepresentation,
};
use liquid_protocol::{Problem, Uuid};
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;

pub struct LedgerReservation {
    pub id: Uuid,
    pub generation: u64,
    pub total: u64,
    pub ack: oneshot::Sender<Result<(), Problem>>,
}

/// Sequential coverage is a verified prefix; segmented coverage lives in SQLite.
/// A recovery source remains authoritative until block adoption finishes, so a
/// crash during paged replay cannot discard its still-reusable durable blocks.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Checkpoint {
    #[serde(default)]
    pub segmented: bool,
    #[serde(default)]
    pub ledger_generation: Option<u64>,
    #[serde(default)]
    pub recovery_generation: Option<u64>,
    pub file_identity: LocalFileIdentity,
    pub durable_bytes: u64,
    pub prefix_sha256: String,
    pub representation: Option<ObservedRepresentation>,
}

pub struct CheckpointUpdate {
    pub id: Uuid,
    pub generation: u64,
    pub point: Checkpoint,
    pub blocks: Vec<BlockRecord>,
    pub reset_blocks: bool,
    pub ack: oneshot::Sender<Result<(), Problem>>,
}

#[derive(Clone)]
pub struct CheckpointSink {
    pub sender: mpsc::Sender<CheckpointUpdate>,
    /// Separate bounded control lane; no payload bytes or UI messages.
    pub reservation_sender: Option<mpsc::Sender<LedgerReservation>>,
    pub id: Uuid,
    pub generation: u64,
}
impl CheckpointSink {
    /// The actor grants the whole destination ledger before even the probe
    /// body is read. Cancellation may leave a granted reservation; Finished
    /// retains responsibility for releasing it after the worker closes.
    pub async fn reserve_ledger(
        &self,
        total: u64,
        cancel: &CancellationToken,
    ) -> Result<bool, Problem> {
        let sender = self.reservation_sender.as_ref().ok_or_else(unavailable)?;
        let (ack, received) = oneshot::channel();
        let message = LedgerReservation {
            id: self.id,
            generation: self.generation,
            total,
            ack,
        };
        tokio::select! { biased;
            _ = cancel.cancelled() => return Ok(false),
            result = sender.send(message) => result.map_err(|_| unavailable())?,
        }
        tokio::select! { biased;
            _ = cancel.cancelled() => Ok(false),
            result = received => { result.map_err(|_| unavailable())??; Ok(true) },
        }
    }
    /// Only call on a dedicated disk thread, after write + sync. Wait for commit
    /// before advancing durable coverage. Closing the actor receiver unblocks it.
    pub fn commit(&self, point: Checkpoint) -> Result<(), Problem> {
        self.commit_blocks(point, Vec::new(), false)
    }

    pub fn commit_blocks(
        &self,
        point: Checkpoint,
        blocks: Vec<BlockRecord>,
        reset_blocks: bool,
    ) -> Result<(), Problem> {
        if blocks.len() > crate::block_ledger::MAX_DELTA_BLOCKS {
            return Err(unavailable());
        }
        let (ack, receiver) = oneshot::channel();
        self.sender
            .blocking_send(CheckpointUpdate {
                id: self.id,
                generation: self.generation,
                point,
                blocks,
                reset_blocks,
                ack,
            })
            .map_err(|_| unavailable())?;
        receiver.blocking_recv().map_err(|_| unavailable())?
    }
}

/// Stop accepting checkpoints and release every producer waiting for an ACK.
/// A permit reserved before `close` can still enqueue afterward: draining with
/// `try_recv` would miss that producer and deadlock a subsequent worker join.
/// Tokio guarantees `None` only after all reserved permits have been released.
pub async fn reject_pending(receiver: &mut mpsc::Receiver<CheckpointUpdate>) {
    receiver.close();
    while let Some(update) = receiver.recv().await {
        let _ = update.ack.send(Err(unavailable()));
    }
}

pub async fn reject_reservations(receiver: &mut mpsc::Receiver<LedgerReservation>) {
    receiver.close();
    while let Some(message) = receiver.recv().await {
        let _ = message.ack.send(Err(unavailable()));
    }
}

fn unavailable() -> Problem {
    Problem::new(
        "checkpoint_unavailable",
        "No se pudo confirmar el checkpoint",
        "Conserva el temporal y vuelve a conectar al daemon",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn closing_reservation_lane_waits_for_permits_and_rejects_the_late_request() {
        let (sender, mut receiver) = mpsc::channel(1);
        let permit = sender.clone().reserve_owned().await.unwrap();
        let drain = tokio::spawn(async move { reject_reservations(&mut receiver).await });
        timeout(Duration::from_secs(5), sender.closed())
            .await
            .unwrap();
        assert!(!drain.is_finished());
        let (ack, received) = oneshot::channel();
        permit.send(LedgerReservation {
            id: Uuid::new_v4(),
            generation: 7,
            total: 4 * 1024 * 1024,
            ack,
        });
        let problem = timeout(Duration::from_secs(5), received)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err();
        assert_eq!(problem.code, "checkpoint_unavailable");
        timeout(Duration::from_secs(5), drain)
            .await
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn closing_waits_for_an_outstanding_permit_and_rejects_its_late_update() {
        let (sender, mut receiver) = mpsc::channel(1);
        // This is the interval inside Sender::send after reserve succeeds and
        // before Permit::send, made deterministic without scheduling races.
        let permit = sender.clone().reserve_owned().await.unwrap();
        let drain = tokio::spawn(async move { reject_pending(&mut receiver).await });
        timeout(Duration::from_secs(5), sender.closed())
            .await
            .unwrap();
        assert!(
            !drain.is_finished(),
            "an outstanding permit must keep the drain open"
        );

        let (ack, received) = oneshot::channel();
        permit.send(CheckpointUpdate {
            id: Uuid::new_v4(),
            generation: 7,
            point: Checkpoint {
                segmented: false,
                ledger_generation: None,
                recovery_generation: None,
                // Only control-channel data is exercised; no filesystem claim.
                file_identity: LocalFileIdentity::Unix {
                    device: 1,
                    inode: 2,
                },
                durable_bytes: 0,
                prefix_sha256: "0".repeat(64),
                representation: None,
            },
            blocks: Vec::new(),
            reset_blocks: false,
            ack,
        });
        let error = timeout(Duration::from_secs(5), received)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err();
        assert_eq!(error.code, "checkpoint_unavailable");
        timeout(Duration::from_secs(5), drain)
            .await
            .unwrap()
            .unwrap();
    }
}
