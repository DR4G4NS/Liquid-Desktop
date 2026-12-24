"""Read-only libarchive decoder. CWD is an exclusive private staging directory.
The supervisor supplies a verified input snapshot, limits, and a stdin-only password.
"""
import ctypes as c
import errno
import os
import shutil
import sys

BAD, BUDGET, PASSWORD, UNSUPPORTED = 20, 21, 22, 23
try:
    if os.name == "nt":
        # SystemRoot comes from GetWindowsDirectoryW in the job supervisor.
        lib = c.CDLL(os.path.join(os.environ["SystemRoot"], "System32", "archiveint.dll"))
    else:
        lib = c.CDLL("libarchive.so.13")
except OSError:
    sys.exit(UNSUPPORTED)

ptr, text, i64 = c.c_void_p, c.c_char_p, c.c_int64
def fn(name, result, *args):
    f = getattr(lib, name, None)
    if f is None:
        sys.exit(UNSUPPORTED)
    f.restype, f.argtypes = result, list(args)
    return f

reader = fn("archive_read_new", ptr)()
if not reader:
    sys.exit(BUDGET)
def checked(value, code=BAD):
    if value < 0:
        message = fn("archive_error_string", text, ptr)(reader) or b""
        message = message.lower()
        if any(s in message for s in (b"encryption", b"crypto", b"encrypted")) and any(
                s in message for s in (b"unsupported", b"not supported", b"unavailable")):
            sys.exit(25)
        if any(s in message for s in (b"passphrase", b"password", b"encrypted")):
            sys.exit(PASSWORD)
        sys.exit(code)

for family in ("filter_none", "filter_gzip", "filter_bzip2", "filter_xz", "filter_zstd",
               "format_tar", "format_zip", "format_7zip"):
    # A filter that requires an external helper is not authorized.
    checked(fn("archive_read_support_" + family, c.c_int, ptr)(reader), UNSUPPORTED)
password = sys.stdin.buffer.read(1025)
if len(password) > 1024 or b"\x00" in password:
    sys.exit(BAD)
if password:
    checked(fn("archive_read_add_passphrase", c.c_int, ptr, text)(reader, password), PASSWORD)
archive, max_files, max_bytes = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
max_bytes = min(max_bytes, max(1 << 20, os.stat(archive).st_size * 256))
if os.name == "nt":
    checked(fn("archive_read_open_filename_w", c.c_int, ptr, c.c_wchar_p, c.c_size_t)(
        reader, archive, 65536))
else:
    checked(fn("archive_read_open_filename", c.c_int, ptr, text, c.c_size_t)(
        reader, os.fsencode(archive), 65536))
next_header = fn("archive_read_next_header", c.c_int, ptr, c.POINTER(ptr))
data = fn("archive_read_data", c.c_ssize_t, ptr, ptr, c.c_size_t)
pathname = fn("archive_entry_pathname_utf8", text, ptr)
filetype = fn("archive_entry_filetype", c.c_uint, ptr)
size = fn("archive_entry_size", i64, ptr)
has_size = fn("archive_entry_size_is_set", c.c_int, ptr)
links = [fn("archive_entry_" + n, text, ptr) for n in ("symlink", "hardlink")]
# No extracted modes, owners, xattrs, sparse extents, links or special device nodes.
buffer = c.create_string_buffer(65536)
total, entries = 0, 0
seen, nodes = set(), set()
reserved = {"CON", "PRN", "AUX", "NUL", "CLOCK$", "CONIN$", "CONOUT$"}
reserved |= {p + str(i) for p in ("LPT", "COM") for i in range(10)}
reserved |= {p + i for p in ("LPT", "COM") for i in "¹²³"}
try:
    while True:
        e = ptr()
        result = next_header(reader, c.byref(e))
        if result == 1:
            break
        checked(result)
        entries += 1
        if entries > max_files:
            sys.exit(BUDGET)
        name = (pathname(e) or b"").decode("utf8")
        kind = filetype(e)
        while name.startswith("./"):
            name = name[2:]
        if kind == 0o040000:
            name = name.removesuffix("/")
            if name in ("", "."):
                continue
        parts = name.split("/")
        if (len(name.encode()) > 1024 or len(parts) > 32 or kind not in (0o040000, 0o100000)
                or any(getter(e) is not None for getter in links)
                or any(p in ("", ".", "..") or len(p.encode()) > 255 or p[-1] in ". "
                       or any(ord(ch) < 32 or ch in '\\:*?"<>|' for ch in p)
                       or p.split(".")[0].upper() in reserved for p in parts)
                or name.casefold() in seen):
            sys.exit(BAD)
        seen.add(name.casefold())
        for depth in range(1, len(parts) + 1):
            nodes.add("/".join(parts[:depth]))
        if len(nodes) > max_files:
            sys.exit(BUDGET)
        if kind == 0o040000:
            os.makedirs(name, mode=0o700, exist_ok=True)
            continue
        if has_size(e) and not 0 <= size(e) <= max_bytes - total:
            sys.exit(BUDGET)
        if len(parts) > 1:
            os.makedirs(os.path.dirname(name), mode=0o700, exist_ok=True)
        with open(name, "xb") as out:
            while True:
                n = data(reader, buffer, len(buffer))
                checked(n)
                if n == 0:
                    break
                total += n
                if total > max_bytes:
                    sys.exit(BUDGET)
                if shutil.disk_usage(".").free < n + (1 << 20):
                    sys.exit(24)
                out.write(buffer.raw[:n])
            out.flush()
            os.fsync(out.fileno())
    checked(fn("archive_read_close", c.c_int, ptr)(reader))
    if not seen:
        sys.exit(BAD)
except OSError as exc:
    sys.exit(24 if exc.errno in (errno.ENOSPC, getattr(errno, "EDQUOT", -1)) else BAD)
except (ValueError, UnicodeError):
    sys.exit(BAD)
finally:
    fn("archive_read_free", c.c_int, ptr)(reader)
