//! Bounded local ingestion of UTF-8 link lists. This does not create or submit
//! a daemon batch. Callers run it on their limited I/O worker, never in render.
use crate::batch::{MAX_BATCH_ENTRIES, MAX_BATCH_TEXT_BYTES};
use std::{
    fmt,
    fs::{self, File},
    io::{self, Read},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

pub const MAX_IMPORT_FILES: usize = 8;
const MAX_IMPORT_PATH_BYTES: usize = 4096;
const READ_CHUNK_BYTES: usize = 4096;
const MAX_INTERRUPTED_READS: usize = 16;
const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchInputErrorKind {
    InvalidSelection,
    MixedDocuments,
    PathTooLong,
    NotRegularFile,
    TooLarge,
    InvalidUtf8,
    UnsupportedControls,
    TooManyEntries,
    EmptyInput,
    ReadFailed,
    Cancelled,
    Busy,
}

/// Only a cause and optional 1-based selection index are retained. Paths,
/// signed URLs, file contents and raw OS error messages are never attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchInputError {
    pub kind: BatchInputErrorKind,
    pub file_index: Option<u8>,
}

impl BatchInputError {
    pub fn new(kind: BatchInputErrorKind) -> Self {
        Self {
            kind,
            file_index: None,
        }
    }

    pub fn code(&self) -> &'static str {
        match self.kind {
            BatchInputErrorKind::MixedDocuments => "mixed_link_documents",
            BatchInputErrorKind::InvalidSelection => "invalid_link_file_selection",
            BatchInputErrorKind::PathTooLong => "link_file_path_too_long",
            BatchInputErrorKind::NotRegularFile => "link_file_not_regular",
            BatchInputErrorKind::TooLarge => "link_input_too_large",
            BatchInputErrorKind::InvalidUtf8 => "link_input_invalid_utf8",
            BatchInputErrorKind::UnsupportedControls => "link_input_controls",
            BatchInputErrorKind::TooManyEntries => "link_input_too_many_entries",
            BatchInputErrorKind::EmptyInput => "link_input_empty",
            BatchInputErrorKind::ReadFailed => "link_file_read_failed",
            BatchInputErrorKind::Cancelled => "link_import_cancelled",
            BatchInputErrorKind::Busy => "link_import_busy",
        }
    }

    pub fn message(&self, english: bool) -> String {
        let message = match (self.kind, english) {
            (BatchInputErrorKind::MixedDocuments, false) => {
                "Importa cada documento XML por separado en una captura vacía."
            }
            (BatchInputErrorKind::MixedDocuments, true) => {
                "Import each XML document separately into an empty capture."
            }
            (BatchInputErrorKind::InvalidSelection, false) => {
                "Selecciona entre 1 y 8 archivos de texto UTF-8."
            }
            (BatchInputErrorKind::InvalidSelection, true) => {
                "Select between 1 and 8 UTF-8 text files."
            }
            (BatchInputErrorKind::PathTooLong, false) => {
                "Selecciona un archivo con una ruta más corta (máximo 4096 bytes)."
            }
            (BatchInputErrorKind::PathTooLong, true) => {
                "Select a file with a shorter path (at most 4096 bytes)."
            }
            (BatchInputErrorKind::NotRegularFile, false) => {
                "Selecciona un archivo regular; no se importan directorios, enlaces simbólicos, dispositivos o pipes."
            }
            (BatchInputErrorKind::NotRegularFile, true) => {
                "Select a regular file; directories, symbolic links, devices and pipes cannot be imported."
            }
            (BatchInputErrorKind::TooLarge, false) => {
                "La entrada supera 64 KiB. Divide el archivo o la selección."
            }
            (BatchInputErrorKind::TooLarge, true) => {
                "Input exceeds 64 KiB. Split the file or selection."
            }
            (BatchInputErrorKind::InvalidUtf8, false) => {
                "Guarda la lista como texto UTF-8; se admite un BOM inicial."
            }
            (BatchInputErrorKind::InvalidUtf8, true) => {
                "Save the list as UTF-8 text; an initial BOM is accepted."
            }
            (BatchInputErrorKind::UnsupportedControls, false) => {
                "Usa un enlace por línea, sin controles distintos de CR y LF."
            }
            (BatchInputErrorKind::UnsupportedControls, true) => {
                "Use one link per line, without controls other than CR and LF."
            }
            (BatchInputErrorKind::TooManyEntries, false) => {
                "La entrada supera 128 líneas no vacías. Divide la lista."
            }
            (BatchInputErrorKind::TooManyEntries, true) => {
                "Input exceeds 128 non-empty lines. Split the list."
            }
            (BatchInputErrorKind::EmptyInput, false) => {
                "La entrada no contiene líneas de enlaces. Elige otra lista."
            }
            (BatchInputErrorKind::EmptyInput, true) => {
                "Input contains no link lines. Choose another list."
            }
            (BatchInputErrorKind::ReadFailed, false) => {
                "No se pudo leer la entrada completa y estable. Comprueba el acceso y vuelve a intentarlo."
            }
            (BatchInputErrorKind::ReadFailed, true) => {
                "Cannot read the complete, stable input. Check access and try again."
            }
            (BatchInputErrorKind::Cancelled, false) => "Importación cancelada.",
            (BatchInputErrorKind::Cancelled, true) => "Import cancelled.",
            (BatchInputErrorKind::Busy, false) => {
                "Una importación sigue terminando. Espera antes de iniciar otra."
            }
            (BatchInputErrorKind::Busy, true) => {
                "An import is still finishing. Wait before starting another."
            }
        };
        match self.file_index {
            Some(index) if english => format!("File {index}: {message}"),
            Some(index) => format!("Archivo {index}: {message}"),
            None => message.into(),
        }
    }
}

impl fmt::Display for BatchInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code(), self.message(true))
    }
}
impl std::error::Error for BatchInputError {}

#[derive(Clone, PartialEq, Eq)]
pub struct ImportedLinks {
    pub text: String,
    pub files: u8,
}

impl fmt::Debug for ImportedLinks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ImportedLinks")
            .field("text_bytes", &self.text.len())
            .field("files", &self.files)
            .finish()
    }
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), BatchInputError> {
    if cancel.load(Ordering::Acquire) {
        Err(BatchInputError::new(BatchInputErrorKind::Cancelled))
    } else {
        Ok(())
    }
}

fn read_bounded<R: Read>(
    mut reader: R,
    cancel: &AtomicBool,
    limit: usize,
) -> Result<Vec<u8>, BatchInputError> {
    let mut bytes = Vec::with_capacity(limit.min(READ_CHUNK_BYTES));
    let mut buffer = [0; READ_CHUNK_BYTES];
    let mut interruptions = 0;
    loop {
        check_cancel(cancel)?;
        // One extra byte distinguishes EOF at the exact limit from excess.
        // Never request or retain a buffer proportional to the source file.
        let request = (limit + 1 - bytes.len()).min(buffer.len());
        let count = match reader.read(&mut buffer[..request]) {
            Ok(count) => count,
            Err(error)
                if error.kind() == io::ErrorKind::Interrupted
                    && interruptions < MAX_INTERRUPTED_READS =>
            {
                interruptions += 1;
                continue;
            }
            Err(_) => return Err(BatchInputError::new(BatchInputErrorKind::ReadFailed)),
        };
        if count == 0 {
            break;
        }
        if count > limit - bytes.len() {
            return Err(BatchInputError::new(BatchInputErrorKind::TooLarge));
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
    check_cancel(cancel)?;
    Ok(bytes)
}

fn decode(mut bytes: Vec<u8>) -> Result<String, BatchInputError> {
    if bytes.starts_with(UTF8_BOM) {
        drop(bytes.drain(..UTF8_BOM.len()));
    }
    let text = String::from_utf8(bytes)
        .map_err(|_| BatchInputError::new(BatchInputErrorKind::InvalidUtf8))?;
    validate_text(&text)?;
    Ok(text)
}

/// XML is reviewed as one document. The daemon checks the number of entries against its format-specific bounds.
pub fn is_xml_capture(text: &str) -> bool {
    text.trim_start().starts_with('<')
}

fn validate_text(text: &str) -> Result<(), BatchInputError> {
    if is_xml_capture(text) {
        if text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
        {
            return Err(BatchInputError::new(
                BatchInputErrorKind::UnsupportedControls,
            ));
        }
        return Ok(());
    }
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\r' | '\n'))
    {
        return Err(BatchInputError::new(
            BatchInputErrorKind::UnsupportedControls,
        ));
    }
    if text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .take(MAX_BATCH_ENTRIES + 1)
        .count()
        > MAX_BATCH_ENTRIES
    {
        return Err(BatchInputError::new(BatchInputErrorKind::TooManyEntries));
    }
    Ok(())
}

fn validate_complete_text(text: &str) -> Result<(), BatchInputError> {
    validate_text(text)?;
    if text.trim().is_empty() {
        return Err(BatchInputError::new(BatchInputErrorKind::EmptyInput));
    }
    Ok(())
}

/// Compose a capture atomically. Replacement is explicit; append never
/// rewrites internal bytes or mutates either source, including on failure.
pub fn merge_text(current: &str, imported: &str, replace: bool) -> Result<String, BatchInputError> {
    if !replace
        && !current.is_empty()
        && !imported.is_empty()
        && (is_xml_capture(current) || is_xml_capture(imported))
    {
        return Err(BatchInputError::new(BatchInputErrorKind::MixedDocuments));
    }
    let length = if replace {
        imported.len()
    } else {
        current
            .len()
            .saturating_add(imported.len())
            .saturating_add(usize::from(!current.is_empty() && !imported.is_empty()))
    };
    if length > MAX_BATCH_TEXT_BYTES {
        return Err(BatchInputError::new(BatchInputErrorKind::TooLarge));
    }
    let mut text = String::with_capacity(length);
    if !replace {
        text.push_str(current);
    }
    if !replace && !current.is_empty() && !imported.is_empty() {
        text.push('\n');
    }
    text.push_str(imported);
    validate_complete_text(&text)?;
    Ok(text)
}

/// Read bounded text, including stdin. This checks text shape, not URL
/// validity: invalid links must still be reviewed through the daemon.
/// Cancellation is checked between reads; it cannot interrupt an OS read
/// which is already blocked. Callers must retain their fixed worker budget.
pub fn read_text<R: Read>(reader: R, cancel: &AtomicBool) -> Result<String, BatchInputError> {
    let text = decode(read_bounded(reader, cancel, MAX_BATCH_TEXT_BYTES)?)?;
    validate_complete_text(&text)?;
    check_cancel(cancel)?;
    Ok(text)
}

/// Import regular files as one reviewable text. Raw bytes (including BOMs)
/// and inserted newline separators share the same 64-KiB aggregate budget.
/// No partial text is returned on error or cancellation.
pub fn read_files(
    paths: &[PathBuf],
    cancel: &AtomicBool,
) -> Result<ImportedLinks, BatchInputError> {
    check_cancel(cancel)?;
    if paths.is_empty() || paths.len() > MAX_IMPORT_FILES {
        return Err(BatchInputError::new(BatchInputErrorKind::InvalidSelection));
    }
    let mut text = String::with_capacity(MAX_BATCH_TEXT_BYTES);
    let mut raw_used = 0;
    for (index, path) in paths.iter().enumerate() {
        let one_file = || -> Result<(String, usize), BatchInputError> {
            check_cancel(cancel)?;
            if path.as_os_str().to_string_lossy().len() > MAX_IMPORT_PATH_BYTES {
                return Err(BatchInputError::new(BatchInputErrorKind::PathTooLong));
            }
            let metadata = fs::symlink_metadata(path)
                .map_err(|_| BatchInputError::new(BatchInputErrorKind::ReadFailed))?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(BatchInputError::new(BatchInputErrorKind::NotRegularFile));
            }
            let separator = usize::from(index != 0);
            let limit = MAX_BATCH_TEXT_BYTES
                .checked_sub(raw_used + separator)
                .ok_or_else(|| BatchInputError::new(BatchInputErrorKind::TooLarge))?;
            if metadata.len() > limit as u64 {
                return Err(BatchInputError::new(BatchInputErrorKind::TooLarge));
            }
            check_cancel(cancel)?;
            let mut file = File::open(path)
                .map_err(|_| BatchInputError::new(BatchInputErrorKind::ReadFailed))?;
            let before = file
                .metadata()
                .map_err(|_| BatchInputError::new(BatchInputErrorKind::ReadFailed))?;
            if !before.is_file() {
                return Err(BatchInputError::new(BatchInputErrorKind::NotRegularFile));
            }
            if before.len() > limit as u64 {
                return Err(BatchInputError::new(BatchInputErrorKind::TooLarge));
            }
            let bytes = read_bounded(&mut file, cancel, limit)?;
            let after = file
                .metadata()
                .map_err(|_| BatchInputError::new(BatchInputErrorKind::ReadFailed))?;
            if bytes.len() as u64 != before.len()
                || after.len() != before.len()
                || before
                    .modified()
                    .ok()
                    .zip(after.modified().ok())
                    .is_some_and(|(a, b)| a != b)
            {
                return Err(BatchInputError::new(BatchInputErrorKind::ReadFailed));
            }
            let count = bytes.len();
            let text = decode(bytes)?;
            if paths.len() > 1 && is_xml_capture(&text) {
                return Err(BatchInputError::new(BatchInputErrorKind::MixedDocuments));
            }
            check_cancel(cancel)?;
            Ok((text, count + separator))
        };
        let (part, used) = one_file().map_err(|mut error| {
            error.file_index = Some((index + 1) as u8);
            error
        })?;
        if index != 0 {
            text.push('\n');
        }
        text.push_str(&part);
        raw_used += used;
        validate_text(&text).map_err(|mut error| {
            error.file_index = Some((index + 1) as u8);
            error
        })?;
    }
    validate_complete_text(&text).map_err(|mut error| {
        if paths.len() == 1 {
            error.file_index = Some(1);
        }
        error
    })?;
    check_cancel(cancel)?;
    Ok(ImportedLinks {
        text,
        files: paths.len() as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn pretty_printed_metalink_counts_files_in_the_daemon_and_must_be_imported_alone() {
        let dir = tempfile::tempdir().unwrap();
        let xml = format!(
            "<metalink>\n{}\n</metalink>",
            "\t<!-- example -->\n".repeat(180)
        );
        let manifest = file(&dir, "sample.meta4", xml.as_bytes());
        let plain = file(&dir, "urls.txt", b"https://example.test/file");
        assert_eq!(read_text(xml.as_bytes(), &running()).unwrap(), xml);
        assert_eq!(
            read_files(std::slice::from_ref(&manifest), &running())
                .unwrap()
                .text,
            xml
        );
        kind(
            read_files(&[plain, manifest], &running()),
            BatchInputErrorKind::MixedDocuments,
        );
        kind(
            merge_text("url", &xml, false),
            BatchInputErrorKind::MixedDocuments,
        );
        assert_eq!(merge_text("url", &xml, true).unwrap(), xml);
    }

    fn running() -> AtomicBool {
        AtomicBool::new(false)
    }
    fn file(directory: &tempfile::TempDir, name: &str, bytes: &[u8]) -> PathBuf {
        let path = directory.path().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
    fn kind<T>(
        result: Result<T, BatchInputError>,
        expected: BatchInputErrorKind,
    ) -> BatchInputError {
        let error = result.err().expect("expected input error");
        assert_eq!(error.kind, expected);
        error
    }

    #[test]
    fn utf8_bom_crlf_and_signed_query_order_are_preserved_without_url_resolution() {
        let raw = "https://example.test/niño?b=2&a=%2f&a=%2F&token=%2B+%2b\r\nq\r\nc\r\n";
        let mut input = UTF8_BOM.to_vec();
        input.extend_from_slice(raw.as_bytes());
        assert_eq!(read_text(Cursor::new(input), &running()).unwrap(), raw);
        assert_eq!(
            read_text(Cursor::new("a\u{feff}b"), &running()).unwrap(),
            "a\u{feff}b"
        );
        kind(
            read_text(Cursor::new(UTF8_BOM), &running()),
            BatchInputErrorKind::EmptyInput,
        );
    }

    #[test]
    fn multiple_files_keep_order_and_boundaries_and_strip_only_each_initial_bom() {
        let directory = tempfile::tempdir().unwrap();
        let first = file(
            &directory,
            "uno-ñ.txt",
            b"\xef\xbb\xbfhttps://example.test/a?token=%2B+\r\n",
        );
        let second = file(
            &directory,
            "two.txt",
            b"\xef\xbb\xbfhttps://example.test/b?z=2&z=1",
        );
        let result = read_files(&[first, second], &running()).unwrap();
        assert_eq!(result.files, 2);
        assert_eq!(
            result.text,
            "https://example.test/a?token=%2B+\r\n\nhttps://example.test/b?z=2&z=1"
        );
    }

    #[test]
    fn exact_raw_budget_is_accepted_and_excess_bom_or_separator_is_rejected() {
        let exact = vec![b'a'; MAX_BATCH_TEXT_BYTES];
        assert_eq!(
            read_text(Cursor::new(&exact), &running()).unwrap().len(),
            MAX_BATCH_TEXT_BYTES
        );
        let mut oversized = exact.clone();
        oversized.push(b'b');
        kind(
            read_text(Cursor::new(oversized), &running()),
            BatchInputErrorKind::TooLarge,
        );
        let mut bom_over = UTF8_BOM.to_vec();
        bom_over.extend_from_slice(&exact);
        kind(
            read_text(Cursor::new(bom_over), &running()),
            BatchInputErrorKind::TooLarge,
        );
        let directory = tempfile::tempdir().unwrap();
        let first = file(&directory, "first.txt", &exact[..MAX_BATCH_TEXT_BYTES - 2]);
        let second = file(&directory, "second.txt", b"b");
        let empty = file(&directory, "empty.txt", b"");
        assert_eq!(
            read_files(&[first.clone(), second.clone()], &running())
                .unwrap()
                .text
                .len(),
            MAX_BATCH_TEXT_BYTES
        );
        let error = kind(
            read_files(&[first, second, empty], &running()),
            BatchInputErrorKind::TooLarge,
        );
        assert_eq!(error.file_index, Some(3));
    }

    #[test]
    fn aggregate_line_limit_rejects_the_whole_selection_without_partial_text() {
        let lines = (0..MAX_BATCH_ENTRIES)
            .map(|i| format!("https://example.test/{i}\r\n"))
            .collect::<String>();
        assert_eq!(read_text(Cursor::new(&lines), &running()).unwrap(), lines);
        kind(
            read_text(Cursor::new(format!("{lines}one-more")), &running()),
            BatchInputErrorKind::TooManyEntries,
        );
        let directory = tempfile::tempdir().unwrap();
        let first = file(&directory, "first.txt", lines.as_bytes());
        let second = file(&directory, "second.txt", b"one-more");
        let error = kind(
            read_files(&[first, second], &running()),
            BatchInputErrorKind::TooManyEntries,
        );
        assert_eq!(error.file_index, Some(2));
    }

    #[test]
    fn invalid_utf8_and_controls_are_errors_but_plain_command_letters_are_only_text() {
        kind(
            read_text(Cursor::new([0xff]), &running()),
            BatchInputErrorKind::InvalidUtf8,
        );
        for value in ["a\0b", "a\tb", "\u{1b}[2J", "\u{85}"] {
            kind(
                read_text(Cursor::new(value), &running()),
                BatchInputErrorKind::UnsupportedControls,
            );
        }
        assert_eq!(
            read_text(Cursor::new("q\nc\r\n"), &running()).unwrap(),
            "q\nc\r\n"
        );
        let directory = tempfile::tempdir().unwrap();
        let good = file(&directory, "good.txt", b"https://example.test/a");
        let bad = file(&directory, "secret-name.txt", &[0xff]);
        assert_eq!(
            kind(
                read_files(&[good, bad], &running()),
                BatchInputErrorKind::InvalidUtf8
            )
            .file_index,
            Some(2)
        );
    }

    #[test]
    fn file_count_path_and_regular_file_guards_are_enforced_before_reading() {
        kind(
            read_files(&[], &running()),
            BatchInputErrorKind::InvalidSelection,
        );
        kind(
            read_files(
                &vec![PathBuf::from("not-opened"); MAX_IMPORT_FILES + 1],
                &running(),
            ),
            BatchInputErrorKind::InvalidSelection,
        );
        kind(
            read_files(
                &[PathBuf::from("x".repeat(MAX_IMPORT_PATH_BYTES + 1))],
                &running(),
            ),
            BatchInputErrorKind::PathTooLong,
        );
        let directory = tempfile::tempdir().unwrap();
        kind(
            read_files(&[directory.path().to_path_buf()], &running()),
            BatchInputErrorKind::NotRegularFile,
        );
        let paths: Vec<_> = (0..MAX_IMPORT_FILES)
            .map(|i| file(&directory, &format!("{i}.txt"), b"q"))
            .collect();
        assert_eq!(
            read_files(&paths, &running()).unwrap().files,
            MAX_IMPORT_FILES as u8
        );
        let sparse = directory.path().join("oversized.txt");
        File::create(&sparse)
            .unwrap()
            .set_len(MAX_BATCH_TEXT_BYTES as u64 + 1)
            .unwrap();
        kind(
            read_files(&[sparse], &running()),
            BatchInputErrorKind::TooLarge,
        );
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_and_unix_sockets_are_not_opened_as_input_files() {
        let directory = tempfile::tempdir().unwrap();
        let target = file(&directory, "regular.txt", b"q");
        let link = directory.path().join("symbolic");
        std::os::unix::fs::symlink(target, &link).unwrap();
        kind(
            read_files(&[link], &running()),
            BatchInputErrorKind::NotRegularFile,
        );
        let socket = directory.path().join("socket");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        kind(
            read_files(&[socket], &running()),
            BatchInputErrorKind::NotRegularFile,
        );
    }

    #[test]
    fn cancelled_input_never_opens_a_path_or_returns_a_partial_capture() {
        let cancelled = AtomicBool::new(true);
        kind(
            read_files(&[PathBuf::from("not-opened")], &cancelled),
            BatchInputErrorKind::Cancelled,
        );
        struct CancelAfterRead<'a> {
            cancel: &'a AtomicBool,
            reads: usize,
        }
        impl Read for CancelAfterRead<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.reads += 1;
                buffer.fill(b'a');
                self.cancel.store(true, Ordering::Release);
                Ok(buffer.len())
            }
        }
        let cancel = running();
        let mut reader = CancelAfterRead {
            cancel: &cancel,
            reads: 0,
        };
        kind(
            read_text(&mut reader, &cancel),
            BatchInputErrorKind::Cancelled,
        );
        assert_eq!(reader.reads, 1);
    }

    #[test]
    fn read_budget_is_finite_even_for_one_byte_reads_and_repeated_interruptions() {
        struct Counted<'a> {
            data: Cursor<&'a [u8]>,
            largest_request: usize,
            read_bytes: usize,
        }
        impl Read for Counted<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.largest_request = self.largest_request.max(buffer.len());
                let count = self.data.read(&mut buffer[..1])?;
                self.read_bytes += count;
                Ok(count)
            }
        }
        let bytes = vec![b'a'; MAX_BATCH_TEXT_BYTES + 100];
        let mut reader = Counted {
            data: Cursor::new(&bytes),
            largest_request: 0,
            read_bytes: 0,
        };
        kind(
            read_text(&mut reader, &running()),
            BatchInputErrorKind::TooLarge,
        );
        assert_eq!(reader.read_bytes, MAX_BATCH_TEXT_BYTES + 1);
        assert!(reader.largest_request <= READ_CHUNK_BYTES);
        struct Interrupted(usize);
        impl Read for Interrupted {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                self.0 += 1;
                Err(io::ErrorKind::Interrupted.into())
            }
        }
        let mut reader = Interrupted(0);
        kind(
            read_text(&mut reader, &running()),
            BatchInputErrorKind::ReadFailed,
        );
        assert_eq!(reader.0, MAX_INTERRUPTED_READS + 1);
    }

    #[test]
    fn error_messages_codes_and_debug_never_contain_paths_urls_or_raw_os_messages() {
        struct Failed;
        impl Read for Failed {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("secret-name.txt?token=signed-secret"))
            }
        }
        let error = kind(
            read_text(Failed, &running()),
            BatchInputErrorKind::ReadFailed,
        );
        for output in [
            format!("{error}"),
            format!("{error:?}"),
            error.message(false),
            error.message(true),
        ] {
            assert!(!output.contains("secret-name"));
            assert!(!output.contains("signed-secret"));
        }
        let directory = tempfile::tempdir().unwrap();
        let error = kind(
            read_files(&[directory.path().join("secret-name.txt")], &running()),
            BatchInputErrorKind::ReadFailed,
        );
        assert_eq!(error.file_index, Some(1));
        assert_eq!(error.code(), "link_file_read_failed");
        assert!(!format!("{error}").contains(&directory.path().to_string_lossy().to_string()));
        assert!(error.message(true).starts_with("File 1:"));
        assert!(error.message(false).starts_with("Archivo 1:"));
        let imported = ImportedLinks {
            text: "https://secret.test/file?token=signed-secret".into(),
            files: 1,
        };
        let debug = format!("{imported:?}");
        assert!(debug.contains("text_bytes"));
        assert!(!debug.contains("secret.test"));
        assert!(!debug.contains("signed-secret"));
    }

    #[test]
    fn empty_aggregate_and_bom_only_are_rejected_without_discarding_nonempty_sibling_files() {
        for value in ["", " \r\n  "] {
            kind(
                read_text(Cursor::new(value), &running()),
                BatchInputErrorKind::EmptyInput,
            );
        }
        let directory = tempfile::tempdir().unwrap();
        let empty = file(&directory, "empty.txt", b"");
        let bom = file(&directory, "bom.txt", UTF8_BOM);
        assert_eq!(
            kind(
                read_files(std::slice::from_ref(&empty), &running()),
                BatchInputErrorKind::EmptyInput
            )
            .file_index,
            Some(1)
        );
        assert_eq!(
            kind(
                read_files(&[empty.clone(), bom], &running()),
                BatchInputErrorKind::EmptyInput
            )
            .file_index,
            None
        );
        let valid = file(&directory, "valid.txt", b"https://example.test/file");
        assert_eq!(
            read_files(&[empty, valid], &running()).unwrap().text,
            "\nhttps://example.test/file"
        );
    }

    #[test]
    fn merge_is_explicit_atomic_and_preserves_raw_queries_and_crlf() {
        let original = "https://example.test/a?token=%2B+&x=1\r\n";
        let incoming = "https://example.test/b?x=2&x=1";
        assert_eq!(
            merge_text(original, incoming, false).unwrap(),
            format!("{original}\n{incoming}")
        );
        assert_eq!(merge_text(original, incoming, true).unwrap(), incoming);
        assert_eq!(merge_text("", incoming, false).unwrap(), incoming);
        assert_eq!(merge_text(original, "", false).unwrap(), original);
        kind(
            merge_text(original, "", true),
            BatchInputErrorKind::EmptyInput,
        );
        kind(
            merge_text(original, "bad\0input", false),
            BatchInputErrorKind::UnsupportedControls,
        );
        // Explicit Replace can repair a previous invalid capture without
        // validating or copying bytes that the user chose to discard.
        assert_eq!(
            merge_text("old\0invalid", incoming, true).unwrap(),
            incoming
        );
        assert_eq!(original, "https://example.test/a?token=%2B+&x=1\r\n");
    }

    #[test]
    fn merge_enforces_the_combined_byte_and_line_budget_without_truncation() {
        let current = "a".repeat(MAX_BATCH_TEXT_BYTES - 2);
        assert_eq!(
            merge_text(&current, "b", false).unwrap().len(),
            MAX_BATCH_TEXT_BYTES
        );
        kind(
            merge_text(&current, "bb", false),
            BatchInputErrorKind::TooLarge,
        );
        assert_eq!(current.len(), MAX_BATCH_TEXT_BYTES - 2);
        let current = (0..MAX_BATCH_ENTRIES)
            .map(|i| format!("https://example.test/{i}\n"))
            .collect::<String>();
        kind(
            merge_text(&current, "https://example.test/one-more", false),
            BatchInputErrorKind::TooManyEntries,
        );
        assert_eq!(
            merge_text(&current, "https://example.test/replacement", true).unwrap(),
            "https://example.test/replacement"
        );
        kind(
            merge_text("", &"x".repeat(MAX_BATCH_TEXT_BYTES + 1), true),
            BatchInputErrorKind::TooLarge,
        );
    }
}
