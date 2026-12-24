//! All HKCU reads, conflict checks and corresponding writes use one KTM transaction.
use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr,
};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{CommitTransaction, CreateTransaction},
    System::Registry::*,
};

const MAX_VALUE: usize = 128 * 1024;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub(super) type Value = (u32, Vec<u8>);
pub(super) fn string(s: &str) -> Value {
    (
        REG_SZ,
        wide(s).into_iter().flat_map(u16::to_le_bytes).collect(),
    )
}
pub(super) fn binary(bytes: Vec<u8>) -> Value {
    (REG_BINARY, bytes)
}
fn code(status: u32) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else if status == windows_sys::Win32::Foundation::ERROR_TRANSACTIONAL_CONFLICT {
        Err(io::Error::from(io::ErrorKind::WouldBlock))
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}
struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}
pub(super) struct Tx(OwnedHandle);
impl Tx {
    pub fn new() -> io::Result<Self> {
        // Closing the last uncommitted handle rolls the transaction back.
        let raw = unsafe {
            CreateTransaction(
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                0,
                0,
                30_000,
                ptr::null(),
            )
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(raw) }))
    }
    fn key(&self, key: &str, create: bool, view: REG_SAM_FLAGS) -> io::Result<Option<Key>> {
        let path = wide(key);
        let mut raw = ptr::null_mut();
        let access = view | KEY_QUERY_VALUE;
        let status = unsafe {
            if create {
                RegCreateKeyTransactedW(
                    HKEY_CURRENT_USER,
                    path.as_ptr(),
                    0,
                    ptr::null(),
                    0,
                    access | KEY_SET_VALUE,
                    ptr::null(),
                    &mut raw,
                    ptr::null_mut(),
                    self.0.as_raw_handle(),
                    ptr::null(),
                )
            } else {
                RegOpenKeyTransactedW(
                    HKEY_CURRENT_USER,
                    path.as_ptr(),
                    0,
                    access,
                    &mut raw,
                    self.0.as_raw_handle(),
                    ptr::null(),
                )
            }
        };
        if matches!(status, ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) {
            return Ok(None);
        }
        code(status)?;
        Ok(Some(Key(raw)))
    }
    pub fn get(&self, key: &str, name: &str) -> io::Result<Option<Value>> {
        self.get_in(key, name, KEY_WOW64_64KEY)
    }
    pub fn get32(&self, key: &str, name: &str) -> io::Result<Option<Value>> {
        self.get_in(key, name, KEY_WOW64_32KEY)
    }
    fn get_in(&self, key: &str, name: &str, view: REG_SAM_FLAGS) -> io::Result<Option<Value>> {
        let Some(key) = self.key(key, false, view)? else {
            return Ok(None);
        };
        let name = wide(name);
        let mut n = 0;
        let mut kind = 0;
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name.as_ptr(),
                ptr::null(),
                &mut kind,
                ptr::null_mut(),
                &mut n,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        code(status)?;
        if n as usize > MAX_VALUE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "registry value exceeds installation limit",
            ));
        }
        let mut b = vec![0; n as usize];
        code(unsafe {
            RegQueryValueExW(
                key.0,
                name.as_ptr(),
                ptr::null(),
                &mut kind,
                b.as_mut_ptr(),
                &mut n,
            )
        })?;
        b.truncate(n as usize);
        Ok(Some((kind, b)))
    }
    pub fn put(&self, key: &str, name: &str, value: &Value) -> io::Result<()> {
        if value.1.len() > MAX_VALUE {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
        let key = self
            .key(key, true, KEY_WOW64_64KEY)?
            .ok_or(io::ErrorKind::NotFound)?;
        code(unsafe {
            RegSetValueExW(
                key.0,
                wide(name).as_ptr(),
                0,
                value.0,
                value.1.as_ptr(),
                value.1.len() as u32,
            )
        })
    }
    pub fn remove(&self, key: &str, name: &str) -> io::Result<()> {
        if self.get(key, name)?.is_none() {
            return Ok(());
        }
        let key = self
            .key(key, true, KEY_WOW64_64KEY)?
            .ok_or(io::ErrorKind::NotFound)?;
        code(unsafe { RegDeleteValueW(key.0, wide(name).as_ptr()) })
    }
    pub fn commit(self) -> io::Result<()> {
        if unsafe { CommitTransaction(self.0.as_raw_handle()) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}
