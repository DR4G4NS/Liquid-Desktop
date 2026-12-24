//! Shared platform identity; serialization and handle semantics are unchanged.
pub use liquid_protocol::file_identity::{LocalFileIdentity, identify};
#[cfg(test)]
use std::{fs::File, io};

#[cfg(all(test, any(windows, unix)))]
mod tests {
    use std::{fs, path::Path};

    use super::*;

    fn open_for_identity(path: &Path) -> io::Result<File> {
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::{
                FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
            };
            // These identity tests permit rename/delete while the handle is
            // alive. Writer exclusion belongs to the transfer owner's tests.
            options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE);
        }
        options.open(path)
    }

    #[test]
    fn reopening_the_same_file_preserves_identity() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("partial.bin");
        fs::write(&path, b"checkpoint fixture")?;
        let first = open_for_identity(&path)?;
        let expected = identify(&first)?;
        drop(first);

        let reopened = open_for_identity(&path)?;
        assert_eq!(identify(&reopened)?, expected);
        Ok(())
    }

    #[test]
    fn hard_links_identify_the_same_object() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("partial.bin");
        let linked_path = directory.path().join("published.bin");
        fs::write(&path, b"hard-link fixture")?;
        let original = open_for_identity(&path)?;
        fs::hard_link(&path, &linked_path)?;
        let linked = open_for_identity(&linked_path)?;

        assert_eq!(identify(&original)?, identify(&linked)?);
        Ok(())
    }

    #[test]
    fn a_copy_with_identical_bytes_has_a_different_identity() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("partial.bin");
        let copied_path = directory.path().join("copy.bin");
        fs::write(&path, b"same bytes must not authorize adoption")?;
        let original = open_for_identity(&path)?;
        fs::copy(&path, &copied_path)?;
        let copied = open_for_identity(&copied_path)?;

        assert_eq!(fs::read(&path)?, fs::read(&copied_path)?);
        assert_ne!(identify(&original)?, identify(&copied)?);
        Ok(())
    }

    #[test]
    fn rename_preserves_identity_of_the_open_object() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("partial.bin");
        let renamed_path = directory.path().join("renamed.bin");
        fs::write(&path, b"rename fixture")?;
        let opened = open_for_identity(&path)?;
        let expected = identify(&opened)?;

        fs::rename(&path, &renamed_path)?;
        assert!(!path.exists());
        let renamed = open_for_identity(&renamed_path)?;
        assert_eq!(identify(&opened)?, expected);
        assert_eq!(identify(&renamed)?, expected);
        Ok(())
    }

    #[test]
    fn replacing_a_path_does_not_change_the_already_open_handle() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("partial.bin");
        let original_path = directory.path().join("original.bin");
        fs::write(&path, b"equal content")?;
        let opened = open_for_identity(&path)?;
        let expected = identify(&opened)?;

        fs::rename(&path, &original_path)?;
        fs::copy(&original_path, &path)?;
        let replacement = open_for_identity(&path)?;
        assert_eq!(identify(&opened)?, expected);
        assert_ne!(identify(&replacement)?, expected);
        Ok(())
    }

    #[test]
    fn serialization_preserves_platform_and_all_identifier_bits() {
        let identities = [
            LocalFileIdentity::Windows {
                volume: u64::MAX,
                id: [0xff; 16],
            },
            LocalFileIdentity::Unix {
                device: u64::MAX,
                inode: u64::MAX - 1,
            },
        ];
        for identity in identities {
            let encoded = serde_json::to_vec(&identity).unwrap();
            let decoded: LocalFileIdentity = serde_json::from_slice(&encoded).unwrap();
            assert_eq!(identity, decoded);
        }
    }
}
