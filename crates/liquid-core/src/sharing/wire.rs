//! Noise XX authenticates static keys and encrypts all application messages.
//! Discovery returns an untrusted fingerprint for explicit out-of-band comparison.
use super::{CHUNK, Hash, Result, bad, denied, limit, network};
use liquid_protocol::{Uuid, sharing::Offer};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use snow::{Builder, TransportState};
use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
use zeroize::Zeroizing;
const PROTOCOL: &str = "Noise_XX_25519_ChaChaPoly_SHA256";
const MAX_RECORD: usize = 65535;
const DEADLINE: Duration = Duration::from_secs(8);
pub(super) fn private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
    }
}
pub(super) fn endpoint(addr: SocketAddr) -> Result<SocketAddr> {
    if addr.port() == 0 || !private(addr.ip()) {
        Err(bad())
    } else {
        Ok(addr)
    }
}
fn builder<'a>() -> Result<Builder<'a>> {
    Ok(Builder::new(PROTOCOL.parse().map_err(|_| network())?))
}
pub(super) struct Identity {
    pub private: Zeroizing<Vec<u8>>,
    pub fingerprint: String,
}
pub(super) fn validate_secret(key: &[u8], expected: &str) -> bool {
    use snow::{
        params::DHChoice,
        resolvers::{CryptoResolver, DefaultResolver},
    };
    if key.len() != 32 {
        return false;
    }
    let Some(mut dh) = DefaultResolver.resolve_dh(&DHChoice::Curve25519) else {
        return false;
    };
    dh.set(key);
    super::hex(&Sha256::digest(dh.pubkey())) == expected
}
pub(super) fn new_identity() -> Result<Identity> {
    let key = builder()?.generate_keypair().map_err(|_| network())?;
    Ok(Identity {
        private: Zeroizing::new(key.private),
        fingerprint: super::hex(&Sha256::digest(&key.public)),
    })
}
async fn write_record(stream: &mut TcpStream, buf: &[u8]) -> Result<()> {
    let size = u16::try_from(buf.len()).map_err(|_| limit())?;
    timeout(DEADLINE, async {
        stream.write_all(&size.to_be_bytes()).await?;
        stream.write_all(buf).await
    })
    .await
    .map_err(|_| network())?
    .map_err(|_| network())
}
async fn read_record(stream: &mut TcpStream, max: usize) -> Result<Vec<u8>> {
    timeout(DEADLINE, async {
        let size = stream.read_u16().await.map_err(|_| network())? as usize;
        if size == 0 || size > max {
            return Err(bad());
        }
        let mut message = vec![0; size];
        stream
            .read_exact(&mut message)
            .await
            .map_err(|_| network())?;
        Ok(message)
    })
    .await
    .map_err(|_| network())?
}
pub(super) struct Channel {
    pub fingerprint: String,
    keys: TransportState,
    socket: TcpStream,
}
impl Channel {
    pub async fn connect(
        address: SocketAddr,
        identity: &Identity,
        expected: Option<&str>,
    ) -> Result<Self> {
        let socket = timeout(DEADLINE, TcpStream::connect(endpoint(address)?))
            .await
            .map_err(|_| network())?
            .map_err(|_| network())?;
        Self::handshake(socket, identity, true, expected).await
    }
    pub async fn handshake(
        mut socket: TcpStream,
        identity: &Identity,
        client: bool,
        expected: Option<&str>,
    ) -> Result<Self> {
        socket.set_nodelay(true).map_err(|_| network())?;
        let b = builder()?
            .local_private_key(&identity.private)
            .map_err(|_| network())?
            .prologue(b"Liquid LAN artifact transfer v1")
            .map_err(|_| network())?;
        let mut hs = if client {
            b.build_initiator()
        } else {
            b.build_responder()
        }
        .map_err(|_| network())?;
        let mut buf = [0; 256];
        for step in 0..3 {
            if (step % 2 == 0) == client {
                let n = hs.write_message(&[], &mut buf).map_err(|_| denied())?;
                write_record(&mut socket, &buf[..n]).await?;
            } else {
                let msg = read_record(&mut socket, 256).await?;
                if hs.read_message(&msg, &mut buf).map_err(|_| denied())? != 0 {
                    return Err(bad());
                }
            }
            if step == 1
                && client
                && let Some(expected) = expected
            {
                let remote = hs.get_remote_static().ok_or_else(denied)?;
                if super::hex(&Sha256::digest(remote)) != expected {
                    return Err(denied());
                }
            }
        }
        let remote = hs.get_remote_static().ok_or_else(denied)?;
        let fingerprint = super::hex(&Sha256::digest(remote));
        Ok(Self {
            fingerprint,
            keys: hs.into_transport_mode().map_err(|_| network())?,
            socket,
        })
    }
    pub async fn send<T: Serialize>(&mut self, msg: &T) -> Result<()> {
        let data = serde_json::to_vec(msg).map_err(|_| bad())?;
        self.write(&data).await
    }
    pub async fn recv<T: DeserializeOwned>(&mut self) -> Result<T> {
        serde_json::from_slice(&self.read(MAX_RECORD - 16).await?).map_err(|_| bad())
    }
    pub async fn write(&mut self, data: &[u8]) -> Result<()> {
        if data.len() > MAX_RECORD - 16 {
            return Err(limit());
        }
        let mut buf = vec![0; data.len() + 16];
        let n = self
            .keys
            .write_message(data, &mut buf)
            .map_err(|_| network())?;
        write_record(&mut self.socket, &buf[..n]).await
    }
    async fn read(&mut self, max: usize) -> Result<Vec<u8>> {
        let buf = read_record(&mut self.socket, max + 16).await?;
        let mut clear = vec![0; buf.len()];
        let n = self
            .keys
            .read_message(&buf, &mut clear)
            .map_err(|_| denied())?;
        clear.truncate(n);
        Ok(clear)
    }
    // A receiver requests one frame at a time. During a local rate-limit wait,
    // either authenticated endpoint can keep the other's stall timer alive.
    pub async fn charge(
        &mut self,
        body: &crate::scheduler::PayloadBody,
        size: usize,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> Result<()> {
        let waiting = body.charge(size as u32, cancel);
        tokio::pin!(waiting);
        loop {
            tokio::select! { biased;
                outcome=&mut waiting=>return outcome.map(|_|()).map_err(|_|super::stopped()),
                _=tokio::time::sleep(DEADLINE/4)=>self.write(&[2]).await?,
            }
        }
    }
    pub async fn ready(&mut self) -> Result<()> {
        loop {
            match self.read(1).await?.as_slice() {
                [3] => return Ok(()),
                [2] => (),
                _ => return Err(bad()),
            }
        }
    }
    pub async fn block(&mut self, size: usize) -> Result<Vec<u8>> {
        if size == 0 || size > CHUNK {
            return Err(bad());
        }
        self.write(&[3]).await?;
        loop {
            let data = self.read((size + 1).max(256)).await?;
            match data.split_first() {
                Some((&1, payload)) if payload.len() == size => return Ok(payload.to_vec()),
                Some((&2, [])) => (),
                _ => {
                    return Err(match serde_json::from_slice(&data) {
                        Ok(Response::Rejected(code)) => super::transfer::remote_error(&code),
                        _ => network(),
                    });
                }
            }
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    Discover,
    Offers,
    Get {
        grant: Uuid,
        offset: u64,
        expected: Option<String>,
    },
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "result", content = "value", rename_all = "snake_case")]
pub(super) enum Response {
    Hello,
    Offers(Vec<Offer>),
    File(Offer),
    Rejected(String),
}
pub(super) fn digest(block: &[u8]) -> Hash {
    Sha256::digest(block).into()
}
