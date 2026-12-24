//! Shared bounded range fixture for process and storage failure integration.
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{Notify, Semaphore},
    task::{JoinHandle, JoinSet},
    time::{sleep, timeout},
};
#[derive(Clone, Debug)]
pub struct Request {
    pub start: Option<u64>,
    pub end: Option<u64>,
    pub raw: String,
}
pub struct Fixture {
    pub url: String,
    pub requests: Arc<Mutex<Vec<Request>>>,
    pub peak: Arc<AtomicUsize>,
    pub hold_first: Arc<AtomicBool>,
    pub release: Arc<Notify>,
    task: JoinHandle<()>,
}

pub fn payload(start: u64, count: usize) -> Vec<u8> {
    (start..start + count as u64)
        .map(|value| ((value * 13) ^ (value >> 7)) as u8)
        .collect()
}

impl Fixture {
    // mode: 0 valid; 1 ignore every range; 2 wrong data interval;
    // 3 two 503 responses before the first data range succeeds.
    pub async fn start(total: u64, mode: u8, hold_first: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/fixture?token=private",
            listener.local_addr().unwrap()
        );
        let requests = Arc::new(Mutex::new(Vec::new()));
        let records = requests.clone();
        let peak = Arc::new(AtomicUsize::new(0));
        let high = peak.clone();
        let hold_first = Arc::new(AtomicBool::new(hold_first));
        let hold = hold_first.clone();
        let release = Arc::new(Notify::new());
        let wake = release.clone();
        let active = Arc::new(AtomicUsize::new(0));
        let failures = Arc::new(AtomicUsize::new(0));
        let task = tokio::spawn(async move {
            let permits = Arc::new(Semaphore::new(64));
            let mut children = JoinSet::new();
            for _ in 0..128 {
                let (mut socket, _) = listener.accept().await.unwrap();
                let permit = permits.clone().acquire_owned().await.unwrap();
                let records = records.clone();
                let high = high.clone();
                let hold = hold.clone();
                let wake = wake.clone();
                let active = active.clone();
                let failures = failures.clone();
                children.spawn(async move{
                    let _permit=permit;
                    let input=timeout(Duration::from_secs(2),async{
                        let mut bytes=Vec::new();while bytes.len()<16*1024 {bytes.push(socket.read_u8().await?);if bytes.ends_with(b"\r\n\r\n"){return String::from_utf8(bytes).map_err(std::io::Error::other);}}
                        Err(std::io::Error::other("fixture header limit"))
                    }).await;
                    let Ok(Ok(raw))=input else{return;};
                    let lower=raw.to_ascii_lowercase();
                    let range=lower.lines().find_map(|line|line.strip_prefix("range: bytes=")).map(|range|{let(start,end)=range.split_once('-').unwrap();(start.parse::<u64>().unwrap(),if end.is_empty(){total-1}else{end.parse().unwrap()})});
                    records.lock().unwrap().push(Request{start:range.map(|r|r.0),end:range.map(|r|r.1),raw});
                    let count=active.fetch_add(1,Ordering::SeqCst)+1;high.fetch_max(count,Ordering::SeqCst);
                    let serve=async{
                        let probe=range==Some((0,0));
                        if mode==3&&!probe&&failures.fetch_add(1,Ordering::SeqCst)<2{
                            return socket.write_all(b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                        }
                        let partial=range.is_some()&&mode!=1;
                        let(start,end)=if partial{range.unwrap()}else{(0,total-1)};
                        if start>end||end>=total{return Err(std::io::Error::other("invalid test request"));}
                        let range_header=if partial{format!("Content-Range: bytes {}-{end}/{total}\r\n",if mode==2&&!probe{start+1}else{start})}else{String::new()};
                        socket.write_all(format!("HTTP/1.1 {}\r\nETag: \"fixture-v1\"\r\n{range_header}Content-Length: {}\r\nConnection: close\r\n\r\n",if partial{"206 Partial Content"}else{"200 OK"},end-start+1).as_bytes()).await?;
                        if !probe&&start==0&&hold.load(Ordering::SeqCst){
                            timeout(Duration::from_secs(15),wake.notified()).await.map_err(std::io::Error::other)?;
                        }
                        for offset in (start..=end).step_by(32768){
                            let count=(end-offset+1).min(32768)as usize;
                            socket.write_all(&payload(offset,count)).await?;
                            if !probe{sleep(Duration::from_millis(1)).await;}
                        }
                        Ok::<(),std::io::Error>(())
                    }.await;
                    let _=serve;active.fetch_sub(1,Ordering::SeqCst);
                });
            }
            while children.join_next().await.is_some() {}
        });
        Self {
            url,
            requests,
            peak,
            hold_first,
            release,
            task,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}
