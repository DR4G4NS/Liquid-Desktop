//! Runs one authenticated profile RPC outside a client's UI thread.
use crate::{Command, Reply, client::Client};
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub struct ToolWorker {
    profile: String,
    pending: Option<Receiver<Result<Reply, String>>>,
}

impl ToolWorker {
    pub fn new(profile: String) -> Self {
        Self {
            profile,
            pending: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub fn submit(&mut self, command: Command) -> Result<(), String> {
        self.submit_when_ready(command, true)
    }

    /// Filename previews can be requested before the first queue snapshot.
    /// In this case wait for authenticated IPC on this worker, not the UI.
    pub fn submit_when_ready(&mut self, command: Command, connected: bool) -> Result<(), String> {
        if self.busy() {
            return Err("A request is still pending".into());
        }
        let client = Client::new(self.profile.clone())?;
        let (send, receive) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("liquid-tools".into())
            .spawn(move || {
                let result = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| "Cannot start the local IPC worker".to_owned())
                    .and_then(|runtime| {
                        runtime.block_on(async {
                            if !connected {
                                client.wait_for_daemon().await?;
                            }
                            client.call(command).await
                        })
                    });
                let _ = send.send(result);
            })
            .map_err(|_| "Cannot start the local IPC worker".to_owned())?;
        self.pending = Some(receive);
        Ok(())
    }

    pub fn take_result(&mut self) -> Option<Result<Reply, String>> {
        let result = match self.pending.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err("IPC worker stopped before confirming the operation".into())
            }
        };
        self.pending = None;
        Some(result)
    }
}
