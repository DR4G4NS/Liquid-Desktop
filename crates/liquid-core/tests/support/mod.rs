#![allow(dead_code)]
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

pub fn payload(offset: usize, size: usize) -> Vec<u8> {
    (offset..offset + size)
        .map(|i| ((i * 13) ^ (i >> 7)) as u8)
        .collect()
}
/// Loopback-only, at most 16 requests and 16KiB request headers. Mode is a
/// fixture response fault, not a mock of the engine or persistence.
pub struct Fixture {
    pub url: String,
    pub mode: Arc<AtomicU8>, // 0 ranges, 1 ignores ranges, 2 changed ETag, 3 no validator, 4 truncated body
    pub requests: Arc<Mutex<Vec<String>>>,
    task: JoinHandle<()>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl Fixture {
    pub async fn start(size: usize) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/file?fixture=private",
            listener.local_addr().unwrap()
        );
        let mode = Arc::new(AtomicU8::new(0));
        let modes = mode.clone();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let record = requests.clone();
        let task = tokio::spawn(async move {
            for _ in 0..16 {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let mut headers = Vec::new();
                while let Ok(byte) = socket.read_u8().await {
                    headers.push(byte);
                    if headers.ends_with(b"\r\n\r\n") || headers.len() >= 16 * 1024 {
                        break;
                    }
                }
                if !headers.ends_with(b"\r\n\r\n") {
                    continue;
                }
                let headers = String::from_utf8(headers).unwrap();
                let lower = headers.to_ascii_lowercase();
                let range = lower.lines().find_map(|line| {
                    line.strip_prefix("range: bytes=")
                        .and_then(|value| value.split_once('-'))
                        .and_then(|(start, end)| {
                            Some((
                                start.parse::<usize>().ok()?,
                                if end.is_empty() {
                                    None
                                } else {
                                    Some(end.parse::<usize>().ok()?)
                                },
                            ))
                        })
                });
                record.lock().unwrap().push(headers);
                let mode = modes.load(Ordering::SeqCst);
                let partial = range.is_some() && mode != 1;
                let start = if partial { range.unwrap().0 } else { 0 };
                let end = if partial {
                    range
                        .unwrap()
                        .1
                        .map(|end| end.saturating_add(1).min(size))
                        .unwrap_or(size)
                } else {
                    size
                };
                if (start >= size || end <= start) && partial {
                    let _ = socket.write_all(b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                    continue;
                }
                let tag = match mode {
                    2 => "ETag: \"v2\"\r\n",
                    3 => "",
                    _ => "ETag: \"v1\"\r\n",
                };
                let range_header = if partial {
                    format!("Content-Range: bytes {start}-{}/{size}\r\n", end - 1)
                } else {
                    String::new()
                };
                let status = if partial {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                if socket.write_all(format!("HTTP/1.1 {status}\r\n{tag}{range_header}Content-Length: {}\r\nConnection: close\r\n\r\n",end-start).as_bytes()).await.is_err() { continue; }
                for offset in (start..end).step_by(32768) {
                    if mode == 4 && offset >= size / 2 {
                        break;
                    }
                    if socket
                        .write_all(&payload(offset, (end - offset).min(32768)))
                        .await
                        .is_err()
                    {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(2)).await;
                }
            }
        });
        Self {
            url,
            mode,
            requests,
            task,
        }
    }
}
