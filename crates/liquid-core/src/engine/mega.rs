//! Public MEGA files. Only the handle is sent to the API, never the fragment.
//! Only request the single-URL form of the API. The writer authenticates the
//! plaintext, including any revalidated local prefix, before publication.
use aes::{
    Aes128,
    cipher::{BlockDecryptMut, BlockEncrypt, KeyInit, KeyIvInit, block_padding::ZeroPadding},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use liquid_protocol::Problem;
use reqwest::{Client, RequestBuilder, header};
use serde::Deserialize;
use subtle::ConstantTimeEq;
use url::Url;
use zeroize::{Zeroize, Zeroizing};

pub(super) const API_URL: &str = "https://g.api.mega.co.nz/cs";

pub(super) struct Mega {
    handle: String,
    key: Zeroizing<[u8; 32]>,
}

impl Mega {
    pub(super) fn parse(url: &Url) -> Result<Option<Self>, Problem> {
        let host = url.host_str().unwrap_or_default().trim_end_matches('.');
        let host = host.strip_prefix("www.").unwrap_or(host);
        if !matches!(host, "mega.nz" | "mega.co.nz" | "mega.app") {
            return Ok(None);
        }
        let fragment = url.fragment().unwrap_or_default();
        if matches!(url.path(), "/folder" | "/collection")
            || url.path().starts_with("/folder/")
            || url.path().starts_with("/collection/")
            || fragment.starts_with("F!")
            || fragment.starts_with("P!")
        {
            return Err(Problem::new(
                "mega_file_required",
                "Liquid admite archivos públicos de MEGA sin contraseña",
                "Pega el enlace de un solo archivo con su clave",
            ));
        }
        let (handle, key) = if let Some(id) = url.path().strip_prefix("/file/") {
            (id.strip_suffix('/').unwrap_or(id), fragment)
        } else if url.path() == "/" {
            fragment
                .strip_prefix('!')
                .and_then(|rest| rest.split_once('!'))
                .ok_or_else(invalid_link)?
        } else if url.path() == "/file" {
            return Err(invalid_link());
        } else {
            // Preserve ordinary requests such as MEGA's software packages.
            return Ok(None);
        };
        if !matches!(url.scheme(), "http" | "https")
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || handle.len() != 8
            || !base64url(handle)
        {
            return Err(invalid_link());
        }
        let key = key.strip_suffix('=').unwrap_or(key);
        let mut decoded = Zeroizing::new([0; 32]);
        if key.len() != 43 || URL_SAFE_NO_PAD.decode_slice(key, &mut *decoded) != Ok(32) {
            return Err(invalid_link());
        }
        Ok(Some(Self {
            handle: handle.to_owned(),
            key: decoded,
        }))
    }

    pub(super) fn request(&self, client: &Client) -> RequestBuilder {
        let id = uuid::Uuid::new_v4().as_fields().0;
        let app_key = std::env::var("LIQUID_MEGA_APP_KEY")
            .ok()
            .map(Zeroizing::new);
        let command = serde_json::json!([{"a": "g", "g": 1, "ssl": 2, "p": self.handle}]);
        client
            .post(api_endpoint(id, app_key.as_deref().map(String::as_str)))
            .header(header::CONTENT_TYPE, "application/json")
            .body(command.to_string())
    }

    pub(super) fn resolve(&self, body: &[u8]) -> Result<(Url, u64, String, Decryptor), Problem> {
        // A negative status can apply to the entire request, the individual
        // command, or the "e" field of a response containing quota information.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Answer {
            Code(i32),
            File {
                e: Option<i32>,
                g: Option<String>,
                s: Option<u64>,
                at: Option<String>,
            },
        }
        let [answer] = serde_json::from_slice::<[Answer; 1]>(body)
            .map_err(|_| api_error(serde_json::from_slice(body).unwrap_or_default()))?;
        let (location, size, attributes) = match answer {
            Answer::Code(code) => return Err(api_error(code)),
            Answer::File { e: Some(code), .. } if code != 0 => return Err(api_error(code)),
            Answer::File {
                g: Some(g),
                s: Some(s),
                at: Some(at),
                ..
            } if s <= i64::MAX as u64 => (g, s, at),
            _ => return Err(invalid_reply()),
        };
        let url = Url::parse(&location).map_err(|_| invalid_reply())?;
        validate_download_url(&url)?;

        // The two 128-bit halves XOR to the AES key. The second half also
        // supplies the 64-bit CTR nonce and the expected 64-bit file MAC.
        let mut key = Zeroizing::new([0; 16]);
        for (i, byte) in key.iter_mut().enumerate() {
            *byte = self.key[i] ^ self.key[16 + i];
        }
        let name = filename(&attributes, &key)?;
        let decoder = Decryptor::new(&key, &self.key[16..], size);
        Ok((url, size, name, decoder))
    }
}

fn api_endpoint(id: u32, app_key: Option<&str>) -> String {
    // Only a distributor's own optional application key is eligible here.
    // Ignore malformed environment values rather than appending query data.
    let mut endpoint = format!("{API_URL}?id={id}");
    if let Some(key) = app_key.filter(|key| (1..=64).contains(&key.len()) && base64url(key)) {
        endpoint.push_str("&ak=");
        endpoint.push_str(key);
    }
    endpoint
}

fn base64url(value: &str) -> bool {
    value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

pub(super) fn validate_download_url(url: &Url) -> Result<(), Problem> {
    let storage = url
        .domain()
        .and_then(|host| host.strip_suffix(".userstorage.mega.co.nz"))
        .is_some_and(|label| {
            !label.is_empty()
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    if !storage
        || url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || !url.path().starts_with("/dl/")
        || url.path().len() <= 4
        || url.as_str().len() > liquid_protocol::storage::MAX_HTTP_URL_BYTES
    {
        return Err(invalid_reply());
    }
    Ok(())
}

fn filename(attributes: &str, key: &[u8; 16]) -> Result<String, Problem> {
    #[derive(Deserialize)]
    struct Attributes {
        n: String,
    }
    let mut bytes = Zeroizing::new(
        URL_SAFE_NO_PAD
            .decode(attributes)
            .map_err(|_| invalid_reply())?,
    );
    let data = cbc::Decryptor::<Aes128>::new(key.into(), &[0; 16].into())
        .decrypt_padded_mut::<ZeroPadding>(&mut bytes)
        .map_err(|_| invalid_reply())?;
    let json = data.strip_prefix(b"MEGA").ok_or_else(invalid_link)?;
    let Attributes { n } = serde_json::from_slice(json).map_err(|_| invalid_link())?;
    // This is only a suggestion. Never let an unsafe name override the
    // destination, or prevent a download to a user-selected safe path.
    if !liquid_protocol::browser_capture::valid_filename(&n) {
        return Ok("download".to_owned());
    }
    Ok(n)
}

const CHUNK_STEP: usize = 128 * 1024;

pub(super) struct Decryptor {
    cipher: Aes128,
    expected_size: u64,
    expected_mac: [u8; 8],
    position: u64,
    initial_mac: [u8; 16],
    chunk_mac: [u8; 16],
    file_mac: [u8; 16],
    chunk_size: usize,
    in_chunk: usize,
}

impl Decryptor {
    fn new(key: &[u8; 16], parameters: &[u8], size: u64) -> Self {
        let mut initial_mac = [0; 16];
        initial_mac[..8].copy_from_slice(&parameters[..8]);
        initial_mac[8..].copy_from_slice(&parameters[..8]);
        let mut expected_mac = [0; 8];
        expected_mac.copy_from_slice(&parameters[8..]);
        Self {
            cipher: Aes128::new(key.into()),
            expected_size: size,
            expected_mac,
            position: 0,
            initial_mac,
            chunk_mac: initial_mac,
            file_mac: [0; 16],
            chunk_size: CHUNK_STEP,
            in_chunk: 0,
        }
    }

    pub(super) fn update(&mut self, buffer: &mut [u8]) {
        // CTR is indexed by absolute byte position, independent of transport
        // frames. A resumed prefix can end even in the middle of an AES block.
        let mut pos = self.position;
        let mut remaining = &mut *buffer;
        while !remaining.is_empty() {
            let mut stream = self.initial_mac;
            stream[8..].copy_from_slice(&(pos / 16).to_be_bytes());
            self.cipher.encrypt_block((&mut stream).into());
            let skip = (pos % 16) as usize;
            let count = (16 - skip).min(remaining.len());
            let (frame, rest) = remaining.split_at_mut(count);
            for (byte, mask) in frame.iter_mut().zip(&stream[skip..]) {
                *byte ^= mask;
            }
            pos += count as u64;
            remaining = rest;
        }
        self.absorb_plaintext(buffer);
    }

    pub(super) fn absorb_plaintext(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let skip = self.in_chunk % 16;
            let count = (16 - skip).min(bytes.len());
            let (frame, rest) = bytes.split_at(count);
            for (mac, byte) in self.chunk_mac[skip..].iter_mut().zip(frame) {
                *mac ^= byte;
            }
            self.position += count as u64;
            self.in_chunk += count;
            if skip + count == 16 {
                self.cipher.encrypt_block((&mut self.chunk_mac).into());
            }
            if self.in_chunk == self.chunk_size {
                self.fold_chunk();
            }
            bytes = rest;
        }
    }

    fn fold_chunk(&mut self) {
        // Zero padding is implicit: unused bytes in the last block have not
        // been XORed into the previous CBC state.
        if !self.in_chunk.is_multiple_of(16) {
            self.cipher.encrypt_block((&mut self.chunk_mac).into());
        }
        for (file, chunk) in self.file_mac.iter_mut().zip(self.chunk_mac) {
            *file ^= chunk;
        }
        self.cipher.encrypt_block((&mut self.file_mac).into());
        self.chunk_mac = self.initial_mac;
        self.chunk_size = (self.chunk_size + CHUNK_STEP).min(8 * CHUNK_STEP);
        self.in_chunk = 0;
    }

    pub(super) fn finish(mut self) -> Result<(), Problem> {
        if self.in_chunk > 0 {
            self.fold_chunk();
        }
        let mut tag = [0; 8];
        for i in 0..4 {
            tag[i] = self.file_mac[i] ^ self.file_mac[i + 4];
            tag[i + 4] = self.file_mac[i + 8] ^ self.file_mac[i + 12];
        }
        if self.position != self.expected_size || !bool::from(tag.ct_eq(&self.expected_mac)) {
            return Err(Problem::new(
                "mega_integrity",
                "El archivo no coincide con el enlace de MEGA",
                "Comprueba el enlace y descarga el archivo de nuevo",
            ));
        }
        Ok(())
    }
}

impl Drop for Decryptor {
    fn drop(&mut self) {
        // Aes128 also clears its expanded keys via its zeroize feature.
        self.initial_mac.zeroize();
        self.chunk_mac.zeroize();
        self.file_mac.zeroize();
        self.expected_mac.zeroize();
    }
}

fn invalid_link() -> Problem {
    Problem::new(
        "mega_link",
        "El enlace de MEGA está incompleto o la clave no coincide",
        "Copia el enlace completo, incluida la clave después de #",
    )
}

fn invalid_reply() -> Problem {
    Problem::new(
        "mega_response",
        "MEGA no devolvió una descarga válida",
        "Comprueba el enlace en el navegador y vuelve a intentarlo",
    )
}

fn api_error(code: i32) -> Problem {
    match code {
        -17 | -24 | -29 => Problem::new(
            "mega_quota",
            "Se agotó la cuota de MEGA",
            "Espera a que se renueve la cuota y vuelve a intentarlo",
        ),
        -3 | -4 | -6 | -18 | -19 => Problem::new(
            "mega_busy",
            "MEGA no puede atender la solicitud ahora",
            "Espera unos minutos y vuelve a intentarlo",
        ),
        -8 | -9 | -11 | -16 => Problem::new(
            "mega_unavailable",
            "El archivo de MEGA ya no está disponible o es privado",
            "Pide un nuevo enlace público al propietario",
        ),
        -14 => invalid_link(),
        -22 => Problem::new(
            "mega_application",
            "MEGA no reconoce esta aplicación",
            "Comprueba que Liquid tenga una clave de aplicación válida",
        ),
        _ => invalid_reply(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Synthetic vectors produced independently with Node/OpenSSL AES-128-CTR
    // and AES-128-CBC. AES key 000102...0f, nonce c5a1e5f94be2223a. The
    // longer fixtures encrypt to all-zero bytes, so they need no large blob.
    const KEY: &str = "xaDn-k_nJD2cmh2oXOPZ5sWh5flL4iI6lJMXo1Du1-k";
    const LOCATION: &str = "https://gfs1.userstorage.mega.co.nz/dl/private-ticket";
    const ATTRIBUTES: &str = "OcTTNkOxbGP9K9am0CG14FZCqGDZpz77n-Ctq1uoK7A";
    const CIPHER: &str = "BmCtUYlPlLVCk00wc1bmzF5q6Cy98tComw";
    const PLAIN: &[u8] = b"Liquid download fixture.\n";

    fn parse(link: &str) -> Result<Option<Mega>, Problem> {
        Mega::parse(&Url::parse(link).unwrap())
    }

    fn file(key: &str) -> Mega {
        parse(&format!("https://mega.nz/file/Abcdef12#{key}"))
            .unwrap()
            .unwrap()
    }

    fn metadata(location: &str, size: usize, attributes: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!([{"g":location,"at":attributes,"s":size}])).unwrap()
    }

    #[test]
    fn modern_and_legacy_links_never_forward_the_key_or_tracking_parameters() {
        assert_eq!(
            api_endpoint(42, Some("test-key")),
            format!("{API_URL}?id=42&ak=test-key")
        );
        assert_eq!(
            api_endpoint(42, Some("key&sid=other")),
            api_endpoint(42, None)
        );
        let client = Client::new();
        for link in [
            format!("https://www.mega.nz/file/Abcdef12?token=tracking#{KEY}"),
            format!("https://mega.app/file/Abcdef12#{KEY}"),
            format!("http://mega.co.nz/#!Abcdef12!{KEY}"),
        ] {
            let request = parse(&link)
                .unwrap()
                .unwrap()
                .request(&client)
                .build()
                .unwrap();
            assert_eq!(request.method(), reqwest::Method::POST);
            assert_eq!(request.url().scheme(), "https");
            assert_eq!(request.url().host_str(), Some("g.api.mega.co.nz"));
            assert_eq!(request.url().path(), "/cs");
            assert!(!request.url().as_str().contains(KEY));
            assert!(!request.url().as_str().contains("tracking"));
            assert!(!request.headers().contains_key(header::REFERER));
            let body: serde_json::Value =
                serde_json::from_slice(request.body().unwrap().as_bytes().unwrap()).unwrap();
            assert_eq!(
                body,
                serde_json::json!([{"a":"g","p":"Abcdef12","g":1,"ssl":2}])
            );
        }
        for other in [
            LOCATION,
            "https://mega.nz.example/file/Abcdef12",
            "https://mega.nz/linux/pkg.deb",
        ] {
            assert!(parse(other).unwrap().is_none());
        }
    }

    #[test]
    fn reject_folders_passwords_missing_keys_and_invalid_handles_without_secrets() {
        for link in [
            "https://mega.nz/file",
            "https://mega.nz/folder",
            "https://mega.nz/folder/private-handle#private-key",
            "https://mega.nz/#F!private-handle!private-key",
            "https://mega.nz/#P!private-key",
            "https://mega.nz/file/Abcdef12",
            "https://mega.nz/#!Abcdef12",
            "https://mega.nz/file/Abcdef12#private-key",
            "https://mega.nz/file/Abcdef12#AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA$",
            &format!("https://mega.nz/file/Abcdef12/extra#{KEY}"),
            &format!("https://mega.nz:8443/file/Abcdef12#{KEY}"),
        ] {
            let problem = parse(link).err().unwrap();
            assert!(!problem.to_string().contains("private"));
            assert!(!problem.to_string().contains(KEY));
        }
    }

    #[test]
    fn arbitrary_frame_splits_and_non_aligned_resume_authenticate_the_same_file() {
        let mega = file(KEY);
        let body = metadata(LOCATION, PLAIN.len(), ATTRIBUTES);
        let encrypted = URL_SAFE_NO_PAD.decode(CIPHER).unwrap();
        for offset in 0..=PLAIN.len() {
            let (url, size, name, mut decoder) = mega.resolve(&body).unwrap();
            assert_eq!(url.as_str(), LOCATION);
            assert_eq!(size, PLAIN.len() as u64);
            assert_eq!(name, "música.txt");
            for frame in PLAIN[..offset].chunks(7) {
                decoder.absorb_plaintext(frame);
            }
            let mut tail = encrypted[offset..].to_vec();
            for frame in tail.chunks_mut(3) {
                decoder.update(frame);
            }
            assert_eq!(tail.as_slice(), &PLAIN[offset..]);
            decoder.finish().unwrap();
        }
    }

    #[test]
    fn authenticates_exact_boundaries_and_chunks_beyond_the_ramp() {
        for (size, key) in [
            (0, "xaDn-k_nJD0ICQoLDA0OD8Wh5flL4iI6AAAAAAAAAAA"),
            (16, "xaDn-k_nJD0gs5-X0WCDvsWh5flL4iI6KLqVnN1tjbE"),
            (131_072, "xaDn-k_nJD1166TKjo18i8Wh5flL4iI6feKuwYKAcoQ"),
            (5_898_253, "xaDn-k_nJD223SliKY3QS8Wh5flL4iI6vtQjaSWA3kQ"),
        ] {
            let mut decoder = file(key)
                .resolve(&metadata(LOCATION, size, ATTRIBUTES))
                .unwrap()
                .3;
            let mut remaining = size;
            while remaining != 0 {
                let count = remaining.min(4093);
                decoder.update(&mut [0; 4093][..count]);
                remaining -= count;
            }
            decoder.finish().unwrap();
        }
    }

    #[test]
    fn wrong_key_corruption_and_truncation_never_finish() {
        let body = metadata(LOCATION, PLAIN.len(), ATTRIBUTES);
        assert_eq!(
            file(&"A".repeat(43)).resolve(&body).err().unwrap().code,
            "mega_link"
        );
        for damaged in [false, true] {
            let mut decoder = file(KEY).resolve(&body).unwrap().3;
            let mut ciphertext = URL_SAFE_NO_PAD.decode(CIPHER).unwrap();
            if damaged {
                ciphertext[0] ^= 1;
            } else {
                ciphertext.pop();
            }
            decoder.update(&mut ciphertext);
            assert_eq!(decoder.finish().unwrap_err().code, "mega_integrity");
        }
    }

    #[test]
    fn rejects_untrusted_download_targets_malformed_payloads_and_unsafe_names() {
        let mega = file(KEY);
        for location in [
            "https://userstorage.mega.co.nz.example/dl/private",
            "http://gfs1.userstorage.mega.co.nz/dl/private",
            "https://user@gfs1.userstorage.mega.co.nz/dl/private",
            "https://gfs1.userstorage.mega.co.nz:8443/dl/private",
            "https://gfs1.userstorage.mega.co.nz/other/private",
            "https://127.0.0.1/dl/private",
        ] {
            let err = mega
                .resolve(&metadata(location, 25, ATTRIBUTES))
                .err()
                .unwrap();
            assert_eq!(err.code, "mega_response");
            assert!(!err.to_string().contains("private"));
        }
        let unsafe_name = "MkWohr96hKBIOfy4lMNFxN5sG4WVdnymhKNrwp5-g4A"; // ../traversal.bin
        assert_eq!(
            mega.resolve(&metadata(LOCATION, 25, unsafe_name))
                .unwrap()
                .2,
            "download"
        );
        assert!(mega.resolve(&metadata(LOCATION, 25, "AA")).is_err());
        for (body, code) in [
            ("-3", "mega_busy"),
            ("[-16]", "mega_unavailable"),
            (r#"[{"e":-17,"tl":600}]"#, "mega_quota"),
            ("[-22]", "mega_application"),
            ("[-9,-9]", "mega_response"),
            ("<html>private</html>", "mega_response"),
        ] {
            let err = mega.resolve(body.as_bytes()).err().unwrap();
            assert_eq!(err.code, code);
            assert!(!err.to_string().contains("private"));
        }
    }
}
