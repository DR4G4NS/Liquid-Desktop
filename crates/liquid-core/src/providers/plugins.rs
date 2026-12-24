use super::{
    accounts::{Accounts, storage},
    *,
};
use ring::signature;
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs::OpenOptions, io::Read, path::PathBuf};
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimitsBuilder};

const PACKAGE_BYTES: usize = 256 * 1024;
const MODULE_BYTES: usize = 112 * 1024;
const GUEST_MEMORY: usize = 1024 * 1024;

fn rejected() -> Problem {
    problem(
        "provider_plugin_rejected",
        "El adaptador no cumple el contrato firmado",
        "Comprueba el paquete, la clave pública del autor y la versión del SDK",
    )
}
fn trap() -> Problem {
    problem(
        "provider_plugin_trap",
        "El adaptador excedió sus límites o devolvió datos inválidos",
        "Revisa el adaptador o vuelve a la versión anterior",
    )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload: String,
    signature: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    sdk: u16,
    permissions: [String; 1],
    id: String,
    origin: String,
    version: u64,
    module_sha256: String,
    module_hex: String,
}
struct Signed {
    info: PluginInfo,
    key: String,
    bytes: Vec<u8>,
    module: Vec<u8>,
}
fn hex(input: &str, max: usize) -> Result<Vec<u8>, Problem> {
    if input.is_empty()
        || input.len() > 2 * max
        || !input.len().is_multiple_of(2)
        || !input.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(rejected());
    }
    (0..input.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&input[i..i + 2], 16).map_err(|_| rejected()))
        .collect()
}
impl Signed {
    fn parse(bytes: Vec<u8>, key: &str) -> Result<Self, Problem> {
        if bytes.len() > PACKAGE_BYTES {
            return Err(rejected());
        }
        let envelope: Envelope = serde_json::from_slice(&bytes).map_err(|_| rejected())?;
        if key.len() != 64 || envelope.signature.len() != 128 {
            return Err(rejected());
        }
        signature::UnparsedPublicKey::new(&signature::ED25519, hex(key, 32)?)
            .verify(envelope.payload.as_bytes(), &hex(&envelope.signature, 64)?)
            .map_err(|_| rejected())?;
        let p: Payload = serde_json::from_str(&envelope.payload).map_err(|_| rejected())?;
        if p.sdk != PROVIDER_SDK_VERSION
            || p.permissions != [PLUGIN_COLLECTION_PERMISSION]
            || p.id.is_empty()
            || p.id.len() > 64
            || !p
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || p.version == 0
            || p.version > i64::MAX as u64
        {
            return Err(rejected());
        }
        let url = endpoint(&p.origin)?;
        if p.origin != url.origin().ascii_serialization() || !credential_transport(&url) {
            return Err(rejected());
        }
        let module = hex(&p.module_hex, MODULE_BYTES)?;
        if bytes_hex(&Sha256::digest(&module)) != p.module_sha256 {
            return Err(rejected());
        }
        Ok(Self {
            key: key.to_ascii_lowercase(),
            bytes,
            module,
            info: PluginInfo {
                id: p.id,
                origin: p.origin,
                version: p.version,
                module_sha256: p.module_sha256,
                rollback_version: None,
                previous_origin: None,
            },
        })
    }
    fn read(path: PathBuf, key: &str) -> Result<Self, Problem> {
        if !path.is_absolute() {
            return Err(rejected());
        }
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        }
        let file = options.open(path).map_err(|_| rejected())?;
        let meta = file.metadata().map_err(|_| rejected())?;
        if !meta.is_file() || meta.len() > PACKAGE_BYTES as u64 {
            return Err(rejected());
        }
        let mut bytes = Vec::new();
        file.take((PACKAGE_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| rejected())?;
        let package = Self::parse(bytes, key)?;
        run(&package.module, None)?;
        Ok(package)
    }
}
// No host functions or WASI. Both input and output must lie inside the guest's
// bounded linear memory. Fuel is enabled before instantiating the start function.
fn run(module: &[u8], doc: Option<&[u8]>) -> Result<Vec<u8>, Problem> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, module).map_err(|_| trap())?;
    if module.imports().next().is_some() {
        return Err(rejected());
    }
    let limits = StoreLimitsBuilder::new()
        .memory_size(GUEST_MEMORY)
        .tables(1)
        .table_elements(256)
        .instances(1)
        .memories(1)
        .trap_on_grow_failure(true)
        .build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|lim| lim);
    store.set_fuel(4_000_000).map_err(|_| trap())?;
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .map_err(|_| trap())?;
    let mem = instance.get_memory(&store, "memory").ok_or_else(trap)?;
    let buffer = instance
        .get_typed_func::<i32, i32>(&store, "input")
        .map_err(|_| trap())?;
    let transform = instance
        .get_typed_func::<(i32, i32), i64>(&store, "resolve")
        .map_err(|_| trap())?;
    let Some(input) = doc else {
        return Ok(Vec::new());
    };
    if input.len() > adapters::MAX_DOCUMENT {
        return Err(trap());
    }
    let at = buffer
        .call(&mut store, input.len() as i32)
        .map_err(|_| trap())?;
    mem.write(&mut store, at as u32 as usize, input)
        .map_err(|_| trap())?;
    let span = transform
        .call(&mut store, (at, input.len() as i32))
        .map_err(|_| trap())? as u64;
    let len = (span as u32) as usize;
    if len == 0 || len > adapters::MAX_DOCUMENT {
        return Err(trap());
    }
    let mut out = vec![0; len];
    mem.read(&store, (span >> 32) as usize, &mut out)
        .map_err(|_| trap())?;
    Ok(out)
}

pub(super) struct Selected {
    pub id: String,
    pub version: u64,
    pub module: Vec<u8>,
}

type Installed = (String, Vec<u8>, Option<Vec<u8>>, i64);
impl Accounts {
    fn installed(&self, id: &str) -> Result<Option<Installed>, Problem> {
        self.db
            .query_row(
                "SELECT signer,active,previous,high_version FROM plugins WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(storage)
    }
    fn describe(&self, id: &str) -> Result<PluginInfo, Problem> {
        let (key, active, previous, _) = self.installed(id)?.ok_or_else(rejected)?;
        let mut info = Signed::parse(active, &key)?.info;
        if let Some(prior) = previous {
            let prior = Signed::parse(prior, &key)?.info;
            info.rollback_version = Some(prior.version);
            info.previous_origin = (info.origin != prior.origin).then_some(prior.origin);
        }
        Ok(info)
    }
    fn plugins(&self) -> Resolution {
        let mut stmt = self
            .db
            .prepare("SELECT id FROM plugins ORDER BY id")
            .map_err(storage)?;
        let ids = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(storage)?;
        let plugins = ids
            .map(|r| self.describe(&r.map_err(storage)?))
            .collect::<Result<Vec<_>, Problem>>()?;
        Ok(ProviderReply::Plugins { plugins })
    }
    fn review(&self, p: &Signed) -> Result<(String, PluginInfo), Problem> {
        let mut h = Sha256::new();
        h.update(b"liquid-provider-install-v1");
        h.update(p.key.as_bytes());
        h.update(Sha256::digest(&p.bytes));
        let mut info = p.info.clone();
        // Reserve both the current and rollback scopes for each installed package.
        let occupied:bool=self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM plugins WHERE id<>?1 AND (origin=?2 OR json_extract(json_extract(CAST(previous AS TEXT),'$.payload'),'$.origin')=?2))",
            params![info.id,info.origin],|r|r.get(0)).map_err(storage)?;
        if occupied {
            return Err(rejected());
        }
        if let Some((key, active, _, highest)) = self.installed(&info.id)? {
            let old = Signed::parse(active, &key)?;
            if key != p.key || info.version <= u64::try_from(highest).map_err(|_| rejected())? {
                return Err(rejected());
            }
            info.previous_origin =
                (info.origin != old.info.origin).then_some(old.info.origin.clone());
            h.update(highest.to_le_bytes());
            h.update(Sha256::digest(&old.bytes));
            let good = self
                .db
                .query_row(
                    "SELECT good FROM plugin_health WHERE id=?1",
                    [&info.id],
                    |r| r.get::<_, Vec<u8>>(0),
                )
                .optional()
                .map_err(storage)?;
            info.rollback_version = Some(match good {
                Some(bytes) => {
                    h.update(Sha256::digest(&bytes));
                    Signed::parse(bytes, &key)?.info.version
                }
                None => old.info.version,
            });
        } else {
            let used: u32 = self
                .db
                .query_row("SELECT COUNT(*) FROM plugins", [], |r| r.get(0))
                .map_err(storage)?;
            if used >= 16 {
                return Err(rejected());
            }
        }
        Ok((bytes_hex(&h.finalize()), info))
    }
    fn activate(&self, p: Signed, expected: String) -> Resolution {
        if self.review(&p)?.0 != expected {
            return Err(rejected());
        }
        self.db.execute("INSERT INTO plugins(id,origin,signer,active,high_version) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(id) DO UPDATE SET origin=excluded.origin,previous=COALESCE((SELECT good FROM plugin_health WHERE id=excluded.id),active),active=excluded.active,high_version=excluded.high_version",
            params![p.info.id,p.info.origin,p.key,p.bytes,i64::try_from(p.info.version).map_err(|_|rejected())?]).map_err(storage)?;
        self.plugins()
    }
    pub(super) fn plugin_at(&self, origin: &str) -> Result<Option<Selected>, Problem> {
        let row = self
            .db
            .query_row(
                "SELECT signer,active FROM plugins WHERE origin=?1",
                [origin],
                |r| Ok((r.get::<_, String>(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(storage)?;
        row.map(|(key, bytes)| {
            Signed::parse(bytes, &key).map(|p| Selected {
                id: p.info.id,
                version: p.info.version,
                module: p.module,
            })
        })
        .transpose()
    }
    pub(super) fn mark_good(&self, id: &str, version: u64) -> Result<(), Problem> {
        // A request already in flight may finish after the operator installed another version.
        let Some((key, active, _, _)) = self.installed(id)? else {
            return Ok(());
        };
        if Signed::parse(active, &key)?.info.version == version {
            self.db.execute("INSERT INTO plugin_health(id,good) SELECT id,active FROM plugins WHERE id=?1 ON CONFLICT(id) DO UPDATE SET good=excluded.good WHERE good<>excluded.good",[id]).map_err(storage)?;
        }
        Ok(())
    }
    fn rollback(&mut self, id: &str) -> Resolution {
        let (key, _, previous, _) = self.installed(id)?.ok_or_else(rejected)?;
        let prior = previous.ok_or_else(rejected)?;
        let origin = Signed::parse(prior.clone(), &key)?.info.origin;
        let tx = self.db.transaction().map_err(storage)?;
        tx.execute(
            "UPDATE plugins SET origin=?3,active=?2,previous=NULL WHERE id=?1",
            params![id, prior, origin],
        )
        .map_err(storage)?;
        tx.execute(
            "DELETE FROM plugin_health WHERE id=?1 AND good<>?2",
            params![id, prior],
        )
        .map_err(storage)?;
        tx.commit().map_err(storage)?;
        self.plugins()
    }
}
impl ProviderService {
    pub(super) async fn plugin_command(&self, op: ProviderRequest) -> Resolution {
        let (path, key, confirmation) = match op {
            ProviderRequest::Plugins => return self.db(|db| db.plugins()).await,
            ProviderRequest::RollbackPlugin { id } => {
                return self.db(move |db| db.rollback(&id)).await;
            }
            ProviderRequest::ReviewPlugin {
                package,
                trusted_key,
            } => (package, trusted_key, None),
            ProviderRequest::InstallPlugin {
                package,
                trusted_key,
                review_sha256,
            } => (package, trusted_key, Some(review_sha256)),
            _ => return Err(invalid()),
        };
        let p = tokio::task::spawn_blocking(move || Signed::read(path, &key))
            .await
            .map_err(|_| trap())??;
        self.db(move |db| match confirmation {
            Some(expected) => db.activate(p, expected),
            None => {
                let (review_sha256, plugin) = db.review(&p)?;
                Ok(ProviderReply::PluginReview {
                    plugin,
                    review_sha256,
                })
            }
        })
        .await
    }
}
pub(super) async fn transform(module: Vec<u8>, body: Vec<u8>) -> Result<Vec<u8>, Problem> {
    tokio::task::spawn_blocking(move || run(&module, Some(&body)))
        .await
        .map_err(|_| trap())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    const PREFIX: &[u8] = include_bytes!("../../tests/provider-fixtures/prefixed-v1.wasm");
    const LOOP: &[u8] = include_bytes!("../../tests/provider-fixtures/fuel.wasm");
    fn sign(key: &Ed25519KeyPair, version: u64, module: &[u8], origin: &str) -> Vec<u8> {
        sign_as(key, "prefix", version, module, origin)
    }
    fn sign_as(
        key: &Ed25519KeyPair,
        id: &str,
        version: u64,
        module: &[u8],
        origin: &str,
    ) -> Vec<u8> {
        let payload = serde_json::json!({
            "sdk":1,
            "permissions":[PLUGIN_COLLECTION_PERMISSION],
            "id":id, "origin":origin, "version":version,
            "module_sha256":bytes_hex(&Sha256::digest(module)),
            "module_hex":bytes_hex(module)
        })
        .to_string();
        let signature = bytes_hex(key.sign(payload.as_bytes()).as_ref());
        serde_json::to_vec(&serde_json::json!({"payload":payload,"signature":signature})).unwrap()
    }
    #[test]
    fn a_valid_signature_cannot_grant_an_extra_permission() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[32; 32]).unwrap();
        let package = sign(&key, 1, PREFIX, "https://example.test");
        let mut envelope: serde_json::Value = serde_json::from_slice(&package).unwrap();
        let mut payload: serde_json::Value =
            serde_json::from_str(envelope["payload"].as_str().unwrap()).unwrap();
        payload["permissions"] = serde_json::json!(["transform_collection", "network"]);
        let text = payload.to_string();
        envelope["signature"] = serde_json::json!(bytes_hex(key.sign(text.as_bytes()).as_ref()));
        envelope["payload"] = text.into();
        let result = Signed::parse(
            serde_json::to_vec(&envelope).unwrap(),
            &bytes_hex(key.public_key().as_ref()),
        );
        assert!(matches!(result,Err(p) if p.code=="provider_plugin_rejected"));
    }
    #[test]
    fn guest_memory_bounds_fuel_and_missing_imports_are_explicit() {
        let input = b"LQEU1:\n{\"sdk\":1,\"items\":[]}";
        assert_eq!(run(PREFIX, Some(input)).unwrap(), &input[7..]);
        assert_eq!(
            run(PREFIX, Some(b"<html>login</html>")).unwrap_err().code,
            "provider_plugin_trap"
        );
        assert_eq!(
            run(LOOP, Some(input)).unwrap_err().code,
            "provider_plugin_trap"
        );
        // module imports a host function and includes no WASI or memory of its own
        let with_import = b"\0asm\x01\0\0\0\x01\x04\x01\x60\x00\x00\x02\x07\x01\x01h\x01f\x00\x00";
        assert_eq!(
            run(with_import, None).unwrap_err().code,
            "provider_plugin_rejected"
        );
        let mut large = PREFIX.to_owned();
        let marker = large.windows(4).position(|w| w == [1, 1, 5, 16]).unwrap();
        large[marker + 2] = 32;
        large[marker + 3] = 32;
        assert_eq!(run(&large, None).unwrap_err().code, "provider_plugin_trap");
    }
    #[tokio::test]
    async fn signed_upgrade_pins_scope_and_signer_and_rollback_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("package.json");
        // These fixed keys sign only deterministic test packages.
        let key = Ed25519KeyPair::from_seed_unchecked(&[33; 32]).unwrap();
        let other = Ed25519KeyPair::from_seed_unchecked(&[47; 32]).unwrap();
        let trusted = bytes_hex(key.public_key().as_ref());
        let origin = "http://127.0.0.1:4891";
        let service = ProviderService::open(dir.path()).await.unwrap();
        let review = || ProviderRequest::ReviewPlugin {
            package: dest.clone(),
            trusted_key: trusted.clone(),
        };
        let install = |digest: String| ProviderRequest::InstallPlugin {
            package: dest.clone(),
            trusted_key: trusted.clone(),
            review_sha256: digest,
        };
        std::fs::write(&dest, sign(&key, 1, PREFIX, origin)).unwrap();
        let ProviderReply::PluginReview {
            review_sha256: baseline,
            ..
        } = service.call(review()).await.unwrap()
        else {
            panic!()
        };
        std::fs::write(&dest, sign(&other, 1, PREFIX, origin)).unwrap();
        assert_eq!(
            service
                .call(install(baseline.clone()))
                .await
                .unwrap_err()
                .code,
            "provider_plugin_rejected"
        );
        std::fs::write(&dest, sign(&key, 1, PREFIX, origin)).unwrap();
        service.call(install(baseline)).await.unwrap();
        // A signer cannot move the scope using a confirmation for the old origin.
        std::fs::write(&dest, sign(&key, 2, LOOP, "http://127.0.0.1:1234")).unwrap();
        let ProviderReply::PluginReview {
            plugin,
            review_sha256: pending_move,
        } = service.call(review()).await.unwrap()
        else {
            panic!()
        };
        assert_eq!(plugin.previous_origin.as_deref(), Some(origin));
        assert_eq!(plugin.origin, "http://127.0.0.1:1234");
        assert!(
            service
                .db(|db| db.plugin_at("http://127.0.0.1:1234"))
                .await
                .unwrap()
                .is_none()
        );
        std::fs::write(&dest, sign(&key, 2, LOOP, origin)).unwrap();
        assert!(
            matches!(service.call(install(pending_move)).await, Err(error) if error.code=="provider_plugin_rejected")
        );
        let ProviderReply::PluginReview {
            review_sha256,
            plugin,
        } = service.call(review()).await.unwrap()
        else {
            panic!()
        };
        assert_eq!(plugin.rollback_version, Some(1));
        service.call(install(review_sha256)).await.unwrap();
        drop(service);
        let service = ProviderService::open(dir.path()).await.unwrap();
        let active = service
            .db(|db| db.plugin_at("http://127.0.0.1:4891"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            transform(active.module, b"x".to_vec())
                .await
                .unwrap_err()
                .code,
            "provider_plugin_trap"
        );
        let ProviderReply::Plugins { plugins } = service
            .call(ProviderRequest::RollbackPlugin {
                id: "prefix".into(),
            })
            .await
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(plugins[0].version, 1);
        assert_eq!(plugins[0].rollback_version, None);
        assert_eq!(
            service.call(review()).await.unwrap_err().code,
            "provider_plugin_rejected"
        );
        let active = service
            .db(|db| db.plugin_at("http://127.0.0.1:4891"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            transform(active.module, b"LQEU1:\nworks".to_vec())
                .await
                .unwrap(),
            b"works"
        );
        let other_origin = "http://127.0.0.1:1234";
        std::fs::write(&dest, sign(&key, 3, PREFIX, other_origin)).unwrap();
        let ProviderReply::PluginReview { review_sha256, .. } =
            service.call(review()).await.unwrap()
        else {
            panic!()
        };
        service.call(install(review_sha256)).await.unwrap();
        assert!(
            service
                .db(|db| db.plugin_at("http://127.0.0.1:4891"))
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            service
                .db(|db| db.plugin_at("http://127.0.0.1:1234"))
                .await
                .unwrap()
                .is_some()
        );
        std::fs::write(&dest, sign_as(&key, "different", 1, PREFIX, origin)).unwrap();
        assert!(
            matches!(service.call(review()).await, Err(error) if error.code=="provider_plugin_rejected")
        );
        service
            .call(ProviderRequest::RollbackPlugin {
                id: "prefix".into(),
            })
            .await
            .unwrap();
        assert!(
            service
                .db(|db| db.plugin_at("http://127.0.0.1:4891"))
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            service
                .db(|db| db.plugin_at("http://127.0.0.1:1234"))
                .await
                .unwrap()
                .is_none()
        );
    }
}
