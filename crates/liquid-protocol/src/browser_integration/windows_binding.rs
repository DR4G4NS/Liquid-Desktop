//! The Windows host accepts only a user-scoped, DPAPI-authenticated binding
//! from its fixed HKCU location. The packager writes the reviewed binary value.
use super::binding::Binding;
use std::{ffi::c_void, io, ptr, slice};
use windows_sys::Win32::{
    Foundation::{ERROR_SUCCESS, LocalFree},
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
    System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_SUBKEY_WOW6464KEY, RegGetValueW},
};

pub const KEY: &str = r"Software\Liquid\NativeMessaging";
pub const VALUE: &str = "BindingV1";
const MAX_SEALED: usize = 32768;
const MAX_PLAIN: usize = 16384;
const ENTROPY: &[u8] = b"Liquid/NativeMessaging/per-user-binding-v1";
struct LocalBytes(CRYPT_INTEGER_BLOB);
impl Drop for LocalBytes {
    fn drop(&mut self) {
        if !self.0.pbData.is_null() {
            // All successful CryptoAPI output buffers use LocalAlloc.
            unsafe {
                LocalFree(self.0.pbData.cast());
            }
        }
    }
}
fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    }
}
fn protect(input: &[u8], seal: bool) -> io::Result<Vec<u8>> {
    let (max_input, max_output) = if seal {
        (MAX_PLAIN, MAX_SEALED)
    } else {
        (MAX_SEALED, MAX_PLAIN)
    };
    if input.is_empty() || input.len() > max_input {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let input = blob(input);
    let entropy = blob(ENTROPY);
    let mut output = LocalBytes(CRYPT_INTEGER_BLOB::default());
    // All borrowed buffers stay live; DPAPI authenticates under the current
    // user with no machine-wide flag, prompt or credential collection.
    let ok = unsafe {
        if seal {
            CryptProtectData(
                &input,
                ptr::null(),
                &entropy,
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output.0,
            )
        } else {
            CryptUnprotectData(
                &input,
                ptr::null_mut(),
                &entropy,
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output.0,
            )
        }
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let len = output.0.cbData as usize;
    if len == 0 || len > max_output || output.0.pbData.is_null() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // DPAPI allocated cbData bytes, still owned through LocalBytes.
    Ok(unsafe { slice::from_raw_parts(output.0.pbData, len) }.to_vec())
}
pub fn seal(binding: &Binding) -> io::Result<Vec<u8>> {
    if !binding.valid() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    protect(&serde_json::to_vec(binding)?, true)
}
pub fn load() -> Result<Binding, &'static str> {
    let key: Vec<u16> = KEY.encode_utf16().chain(Some(0)).collect();
    let value: Vec<u16> = VALUE.encode_utf16().chain(Some(0)).collect();
    let mut bytes = vec![0; MAX_SEALED];
    let mut len = bytes.len() as u32;
    // One bounded read of REG_BINARY. Both producer and reader select the
    // 64-bit view; paths, domain decisions and messages cannot redirect it.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_BINARY | RRF_SUBKEY_WOW6464KEY,
            ptr::null_mut(),
            bytes.as_mut_ptr().cast::<c_void>(),
            &mut len,
        )
    };
    if status != ERROR_SUCCESS {
        return Err("binding_unavailable");
    }
    let data = bytes.get(..len as usize).ok_or("binding_invalid")?;
    let binding = open_binding(data).map_err(|_| "binding_invalid")?;
    binding.valid().then_some(binding).ok_or("binding_invalid")
}

/// Authenticate and decode the reviewed user binding. A diagnostic can compare
/// the saved directory with the client's current environment before dispatch.
pub fn open_binding(data: &[u8]) -> io::Result<Binding> {
    let plain = protect(data, false)?;
    let binding: Binding = serde_json::from_slice(&plain)?;
    binding
        .valid_shape()
        .then_some(binding)
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsString, path::PathBuf};
    #[test]
    fn roundtrip_authenticates_binding_and_rejects_wrong_origin_or_modified_bytes() {
        let mut record = Binding {
            v: 1,
            binding_id: String::new(),
            profile: "sdk-test".into(),
            profile_directory: crate::transport::profile_dir("sdk-test").unwrap(),
            intake_directory: PathBuf::from(r"C:\試験\carpeta"),
            chromium_origin: format!("chrome-extension://{}/", "a".repeat(32)),
            firefox_addon_id: "qa@example.test".into(),
            firefox_manifest_path: PathBuf::from(r"C:\試験\firefox.json"),
        };
        record.binding_id = record.fingerprint().unwrap();
        let mut sealed = seal(&record).unwrap();
        let decoded = open_binding(&sealed).unwrap();
        assert_eq!(decoded.binding_id, record.binding_id);
        assert!(decoded.accepts(&[
            OsString::from(&decoded.chromium_origin),
            "--parent-window=0".into()
        ]));
        assert!(!decoded.accepts(&[OsString::from(&decoded.chromium_origin), "--other=1".into()]));
        assert!(decoded.accepts(&[
            decoded.firefox_manifest_path.clone().into_os_string(),
            decoded.firefox_addon_id.clone().into()
        ]));
        let tail = sealed.last_mut().unwrap();
        *tail ^= 0x80;
        assert!(open_binding(&sealed).is_err());
    }
}
