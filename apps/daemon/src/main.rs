use clap::Parser;
use fs2::FileExt;
use interprocess::local_socket::tokio::prelude::*;
use liquid_core::{service::Service, store::Store};
use liquid_protocol::{Command, Request, Response, transport::*};
use std::{fs::OpenOptions, sync::Arc};
use tokio::sync::Semaphore;

#[derive(Parser)]
#[command(name = "liquidd", version, about = "Liquid local download service")]
struct Args {
    #[arg(long, default_value = "default")]
    profile: String,
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    #[arg(long, requires_all = ["store02_barrier_point", "store02_barrier_bytes"])]
    store02_barrier_fd: Option<i32>,
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    #[arg(long, requires = "store02_barrier_fd", value_parser = ["before-sync", "after-sync-before-commit", "link-created-before-directory-sync", "directory-synced-before-completion", "transfer-drained-before-finished"])]
    store02_barrier_point: Option<String>,
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    #[arg(long, requires = "store02_barrier_fd")]
    store02_barrier_bytes: Option<u64>,
}

fn main() {
    let args = Args::parse();
    let result = run(args);
    if let Err(error) = result {
        eprintln!("liquidd: {error}");
        std::process::exit(1);
    }
}
fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(all(target_os = "linux", feature = "store02-fixtures"))]
    if let (Some(fd), Some(point), Some(bytes)) = (
        args.store02_barrier_fd,
        args.store02_barrier_point.as_deref(),
        args.store02_barrier_bytes,
    ) {
        // Startup exclusively owns the explicitly inherited fixture descriptor.
        // Take it before opening a profile, listener or runtime.
        unsafe { liquid_core::store02_fixture::install(fd, point, bytes)? };
    }
    let directory = prepare_profile(&args.profile)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("daemon.lock"))?;
    lock.try_lock_exclusive()
        .map_err(|_| "Another daemon already owns this profile")?;
    create_auth_key(&args.profile)?;
    let store = Store::open(&directory.join("state.sqlite"))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .max_blocking_threads(4)
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        let listener = listener(&args.profile)?;
        let (service, mut actor) = Service::start(store.clone()).await?;
        let permits = Arc::new(Semaphore::new(16));
        let mut clients = tokio::task::JoinSet::new();
        let mut listener_error = None;
        eprintln!("Liquid daemon ready (local IPC, profile: {})", args.profile);
        let actor_result = loop {
            tokio::select! {
                result = &mut actor => { break result; }
                _ = tokio::signal::ctrl_c() => { let _ = service.call(Command::Shutdown).await; }
                result = listener.accept() => {
                    let stream = match result {
                        Ok(stream) => stream,
                        Err(error) => {
                            listener_error = Some(error);
                            let _ = service.call(Command::Shutdown).await;
                            break actor.await;
                        }
                    };
                    let Ok(permit) = permits.clone().try_acquire_owned() else { drop(stream); continue; };
                    let service = service.clone(); let profile = args.profile.clone();
                    clients.spawn(async move {
                        let _permit = permit;
                        let Ok(Ok(request)) = tokio::time::timeout(RPC_TIMEOUT, async {
                            server_handshake(&stream, &profile).await?;
                            read_frame::<Request>(&mut &stream).await
                        }).await else { return };
                        let deadline = operation_timeout(&request.command);
                        let _ = tokio::time::timeout(deadline, async {
                            let reply = service.call(request.command).await;
                            write_frame(&mut &stream, &Response { request_id: request.request_id, reply }).await
                        }).await;
                    });
                }
                _ = clients.join_next(), if !clients.is_empty() => (),
            }
        };
        // Let the Shutdown reply flush before closing control connections.
        let _ = tokio::time::timeout(RPC_TIMEOUT, async { while clients.join_next().await.is_some() {} }).await;
        clients.abort_all(); while clients.join_next().await.is_some() {}
        store.close().await?;
        actor_result??;
        if let Some(error) = listener_error {
            return Err(error.into());
        }
        Ok::<_, Box<dyn std::error::Error>>(())
    })?;
    drop(lock);
    Ok(())
}
