//! Solicited presence on one selected IPv4 interface. Responses advertise only
//! a TCP port and a public fingerprint. Authentication happens in Noise XX.
use super::{Result, bad, network, valid_id, wire};
use liquid_protocol::{Uuid, sharing::Candidate};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use tokio::{
    net::UdpSocket,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 76, 81);
const PORT: u16 = 41879;
const SIZE: usize = 96;
const QUERIES: &[u8; 8] = b"LQ9C.Q01";
const REPLIES: &[u8; 8] = b"LQ9C.R01";
fn socket(ip: Ipv4Addr, group: bool) -> Result<UdpSocket> {
    if !wire::private(ip.into()) {
        return Err(bad());
    }
    let sock =
        Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(|_| network())?;
    sock.set_nonblocking(true).map_err(|_| network())?;
    sock.set_multicast_if_v4(&ip).map_err(|_| network())?;
    sock.set_multicast_ttl_v4(u32::from(!ip.is_loopback()))
        .map_err(|_| network())?;
    sock.set_multicast_loop_v4(true).map_err(|_| network())?;
    if group {
        #[cfg(target_os = "linux")]
        sock.set_multicast_all_v4(false).map_err(|_| network())?;
        sock.set_reuse_address(true).map_err(|_| network())?;
        // Winsock requires a local unicast address at bind (WSAEADDRNOTAVAIL
        // for the group itself). Stay on the explicitly selected interface.
        let local = if cfg!(windows) { ip } else { GROUP };
        sock.bind(&SocketAddrV4::new(local, PORT).into())
            .map_err(|_| network())?;
        sock.join_multicast_v4(&GROUP, &ip).map_err(|_| network())?;
    } else {
        sock.bind(&SocketAddrV4::new(ip, 0).into())
            .map_err(|_| network())?;
    }
    UdpSocket::from_std(sock.into()).map_err(|_| network())
}
pub(super) struct Responder {
    input: UdpSocket,
    output: UdpSocket,
    tcp_port: u16,
    fp: String,
    ip: Ipv4Addr,
}
impl Responder {
    pub fn new(ip: Ipv4Addr, tcp_port: u16, fp: &str) -> Result<Self> {
        Ok(Self {
            input: socket(ip, true)?,
            output: socket(ip, false)?,
            tcp_port,
            fp: fp.to_owned(),
            ip,
        })
    }
    pub async fn run(self, stop: CancellationToken) {
        let mut buffer = [0; SIZE + 1];
        let mut last = None;
        loop {
            let next = tokio::select! {biased;_=stop.cancelled()=>return,b=self.input.recv_from(&mut buffer)=>b};
            let Ok((n, from)) = next else { return };
            if n != SIZE
                || &buffer[..8] != QUERIES
                || !wire::private(from.ip())
                || from.ip().is_loopback() != self.ip.is_loopback()
                || last.is_some_and(|t: Instant| t.elapsed() < Duration::from_millis(100))
            {
                continue;
            }
            let mut response = [0; SIZE];
            response[..8].copy_from_slice(REPLIES);
            response[8..24].copy_from_slice(&buffer[8..24]);
            response[24..26].copy_from_slice(&self.tcp_port.to_be_bytes());
            response[26..90].copy_from_slice(self.fp.as_bytes());
            last = Some(Instant::now());
            let _ = self.output.send_to(&response, from).await;
        }
    }
}
pub(super) async fn nearby(ip: Ipv4Addr, me: &str) -> Result<Vec<Candidate>> {
    let sock = socket(ip, false)?;
    let nonce = Uuid::new_v4();
    let mut q = [0; SIZE];
    q[..8].copy_from_slice(QUERIES);
    q[8..24].copy_from_slice(nonce.as_bytes());
    sock.send_to(&q, SocketAddrV4::new(GROUP, PORT))
        .await
        .map_err(|_| network())?;
    let deadline = Instant::now() + Duration::from_millis(800);
    let mut found = Vec::new();
    let mut buf = [0; SIZE + 1];
    for _ in 0..64 {
        let Ok(packet) = tokio::time::timeout_at(deadline, sock.recv_from(&mut buf)).await else {
            break;
        };
        let (n, remote) = packet.map_err(|_| network())?;
        if n != SIZE
            || &buf[..8] != REPLIES
            || &buf[8..24] != nonce.as_bytes()
            || !wire::private(remote.ip())
            || remote.ip().is_loopback() != ip.is_loopback()
        {
            continue;
        }
        let Ok(fp) = std::str::from_utf8(&buf[26..90]) else {
            continue;
        };
        let port = u16::from_be_bytes([buf[24], buf[25]]);
        if port != 0
            && valid_id(fp)
            && fp != me
            && !found.iter().any(|c: &Candidate| c.fingerprint == fp)
        {
            found.push(Candidate {
                address: SocketAddr::new(remote.ip(), port),
                fingerprint: fp.to_owned(),
            });
            if found.len() == 16 {
                break;
            }
        }
    }
    Ok(found)
}
