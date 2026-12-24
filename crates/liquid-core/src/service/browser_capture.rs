//! Serializes the browser's decision with the queue. A crash between recording
//! Start and committing Add leaves one immutable key for a confirmed retry.
use super::*;
use crate::store::browser_capture::Change;
use liquid_protocol::browser_capture::{
    CaptureAction, CaptureIdentity, CaptureJob, CapturePhase, CaptureStatus, invalid,
};

impl Actor {
    pub(super) async fn browser_capture(
        &mut self,
        identity: CaptureIdentity,
        action: CaptureAction,
    ) -> Result<Reply, Problem> {
        let start = matches!(
            action,
            CaptureAction::Start {
                browser_paused: true
            }
        );
        let finish = matches!(action, CaptureAction::Finish);
        let mut ticket = self
            .store
            .browser_capture(Change::Client(identity.clone(), action))
            .await?;
        let mut job = match (ticket.phase, ticket.job) {
            (CapturePhase::Starting, None) if start => {
                let offer = ticket.offer.as_ref().ok_or_else(invalid)?;
                match self
                    .add_legacy(
                        StartMode::Immediate,
                        offer.url.clone(),
                        offer.directory.join(&offer.filename),
                        ticket.key.ok_or_else(invalid)?,
                        Some(offer.sha256.clone()),
                        TransferPolicy::default(),
                    )
                    .await?
                {
                    Reply::Job(job) => {
                        ticket.phase = CapturePhase::Active;
                        Some(job)
                    }
                    _ => return Err(invalid()),
                }
            }
            (_, Some(id)) => match self.inspect_retained(id).await? {
                Reply::Job(job) => Some(job),
                // A user may retire a terminal job before the browser observes
                // it. Preserve the original; a retirement does not prove bytes.
                Reply::RetiredRecord(_) => {
                    ticket = self
                        .store
                        .browser_capture(Change::Settle(identity.clone()))
                        .await?;
                    None
                }
                _ => return Err(invalid()),
            },
            _ => None,
        };
        if let Some(current) = &job {
            let offer = ticket.offer.as_ref().ok_or_else(invalid)?;
            let matched = current.state == JobState::Completed
                && current.verification == Verification::Matched
                && current.local_sha256.as_ref() == Some(&offer.sha256)
                && current.expected_sha256.as_ref() == Some(&offer.sha256)
                && current.received == offer.size
                && current.total == Some(offer.size);
            if finish && !matched {
                return Err(invalid());
            }
            if finish
                || (ticket.phase == CapturePhase::Releasing
                    && !matched
                    && matches!(current.state, JobState::Completed | JobState::Cancelled)
                    && !self.active.contains_key(&current.id))
            {
                ticket = self
                    .store
                    .browser_capture(Change::Settle(identity.clone()))
                    .await?;
                job = None;
            } else if ticket.phase == CapturePhase::Releasing {
                if matched {
                    // The completion won the cancel race. The extension can
                    // still verify the receipt and acknowledge it with Finish.
                    ticket.phase = CapturePhase::Active;
                } else if !matches!(
                    current.state,
                    JobState::Finalizing | JobState::Cancelling | JobState::Cancelled
                ) {
                    match self
                        .control_job(SelectionAction::Cancel, current.id, Some(current.revision))
                        .await?
                    {
                        Reply::Job(updated)
                            if updated.state == JobState::Cancelled
                                && !self.active.contains_key(&updated.id) =>
                        {
                            ticket = self
                                .store
                                .browser_capture(Change::Settle(identity.clone()))
                                .await?;
                            job = None;
                        }
                        Reply::Job(updated) => job = Some(updated),
                        _ => return Err(invalid()),
                    }
                }
            }
        } else if finish && !matches!(ticket.phase, CapturePhase::Released | CapturePhase::Absent) {
            return Err(invalid());
        }
        Ok(Reply::BrowserCapture(CaptureStatus {
            identity,
            phase: ticket.phase,
            job: job.map(|j| CaptureJob {
                id: j.id,
                state: j.state,
                verification: j.verification,
                local_sha256: j.local_sha256,
                expected_sha256: j.expected_sha256,
                received: j.received,
                total: j.total,
            }),
        }))
    }
}
