//! Profile-local encrypted credentials. The unlock secret is supplied by the user.
//! The account identity and origin are authenticated along with each credential.
use super::{SecretToken, Uuid, problem, storage};
use liquid_protocol::Problem;
use ring::{
    aead, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::num::NonZeroU32;
use zeroize::Zeroizing;

pub(super) struct Key(Zeroizing<[u8; 32]>);
const ITERATIONS: u32 = 600_000;
const HEADER: &[u8] = b"Liquid provider vault v1";

fn locked() -> Problem {
    problem(
        "vault_unlock_failed",
        "No se pudo desbloquear el almacén de credenciales",
        "Comprueba la frase de acceso y la integridad de la copia del perfil",
    )
}
fn random<const N: usize>() -> Result<[u8; N], Problem> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).map_err(|_| locked())?;
    Ok(bytes)
}
fn aad(id: Uuid, origin: &str) -> Vec<u8> {
    [HEADER, id.as_bytes(), origin.as_bytes()].concat()
}

impl Key {
    fn derive(password: &SecretToken, salt: &[u8]) -> Result<Self, Problem> {
        if !(12..=1024).contains(&password.expose().len()) || salt.len() != 16 {
            return Err(problem(
                "vault_passphrase",
                "La frase debe tener entre 12 y 1024 bytes",
                "Escribe una frase de acceso personal",
            ));
        }
        let mut bytes = Zeroizing::new([0u8; 32]);
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            NonZeroU32::new(ITERATIONS).unwrap(),
            salt,
            password.expose().as_bytes(),
            bytes.as_mut(),
        );
        Ok(Self(bytes))
    }
    fn cipher(&self) -> Result<aead::LessSafeKey, Problem> {
        aead::UnboundKey::new(&aead::AES_256_GCM, self.0.as_ref())
            .map(aead::LessSafeKey::new)
            .map_err(|_| locked())
    }
    fn seal(&self, clear: &[u8], context: &[u8]) -> Result<Vec<u8>, Problem> {
        let nonce = random::<12>()?;
        let mut data = Zeroizing::new(clear.to_vec());
        self.cipher()?
            .seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(context),
                &mut *data,
            )
            .map_err(|_| locked())?;
        Ok([nonce.as_slice(), data.as_slice()].concat())
    }
    fn open(&self, blob: &[u8], context: &[u8]) -> Result<Zeroizing<Vec<u8>>, Problem> {
        if !(28..=4124).contains(&blob.len()) {
            return Err(locked());
        }
        let nonce = aead::Nonce::try_assume_unique_for_key(&blob[..12]).map_err(|_| locked())?;
        let mut data = Zeroizing::new(blob[12..].to_vec());
        let len = self
            .cipher()?
            .open_in_place(nonce, aead::Aad::from(context), &mut data)
            .map_err(|_| locked())?
            .len();
        data.truncate(len);
        Ok(data)
    }
    pub(super) fn unlock(db: &Connection, password: &SecretToken) -> Result<Self, Problem> {
        let meta: Option<(Vec<u8>, Vec<u8>)> = db
            .query_row("SELECT salt,check_tag FROM vault WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()
            .map_err(storage)?;
        if let Some((salt, check)) = meta {
            let key = Self::derive(password, &salt)?;
            if !key.open(&check, HEADER)?.is_empty() {
                return Err(locked());
            }
            return Ok(key);
        }
        let salt = random::<16>()?;
        let key = Self::derive(password, &salt)?;
        db.execute(
            "INSERT INTO vault(id,salt,check_tag) VALUES(1,?1,?2)",
            params![&salt[..], key.seal(&[], HEADER)?],
        )
        .map_err(storage)?;
        Ok(key)
    }
    pub(super) fn token(
        &self,
        db: &Connection,
        id: Uuid,
        origin: &str,
    ) -> Result<Option<SecretToken>, Problem> {
        let blob: Option<Vec<u8>> = db
            .query_row(
                "SELECT ciphertext FROM credentials WHERE account=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage)?;
        blob.map(|value| {
            let clear = self.open(&value, &aad(id, origin))?;
            let text = std::str::from_utf8(&clear).map_err(|_| locked())?;
            Ok(SecretToken::new(text.to_owned()))
        })
        .transpose()
    }
    pub(super) fn save(
        &self,
        db: &Connection,
        id: Uuid,
        origin: &str,
        token: &SecretToken,
    ) -> Result<(), Problem> {
        let secret = self.seal(token.expose().as_bytes(), &aad(id, origin))?;
        db.execute("INSERT INTO credentials(account,ciphertext) VALUES(?1,?2) ON CONFLICT(account) DO UPDATE SET ciphertext=excluded.ciphertext", params![id.to_string(),secret]).map_err(storage)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Accounts;
    use super::*;
    use tempfile::tempdir;

    fn phrase() -> SecretToken {
        SecretToken::new("synthetic vault test password".into())
    }

    #[test]
    fn persisted_tokens_require_unlock_and_are_bound_to_account_and_origin() {
        let dir = tempdir().unwrap();
        let origin = "https://fixture.invalid";
        let token = "synthetic-test-bearer-value";
        let mut accounts = Accounts::open(dir.path().into()).unwrap();
        accounts.unlock_vault(phrase()).unwrap();
        accounts
            .authorize(
                origin.into(),
                "Fixture".into(),
                SecretToken::new(token.into()),
            )
            .unwrap();
        let id = accounts.list().unwrap()[0].id;
        drop(accounts);
        let raw = std::fs::read(dir.path().join("provider-accounts.sqlite3")).unwrap();
        assert!(
            !raw.windows(token.len())
                .any(|bytes| bytes == token.as_bytes())
        );
        let mut accounts = Accounts::open(dir.path().into()).unwrap();
        assert!(accounts.session(id, origin).unwrap().is_none());
        assert!(
            accounts
                .unlock_vault(SecretToken::new("incorrect synthetic password".into()))
                .is_err()
        );
        accounts.unlock_vault(phrase()).unwrap();
        assert_eq!(
            accounts
                .session(id, origin)
                .unwrap()
                .unwrap()
                .token
                .expose(),
            token
        );
        accounts.lock_vault();
        let key = Key::unlock(&accounts.db, &phrase()).unwrap();
        assert!(
            key.token(&accounts.db, id, "https://other.invalid")
                .is_err()
        );
        accounts.forget(id).unwrap();
        assert!(key.token(&accounts.db, id, origin).unwrap().is_none());
    }
}
