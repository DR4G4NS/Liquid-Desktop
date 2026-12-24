"""Generate local archive fixtures for tests from an ASCII payload."""
import ctypes as c
import io
import os
import pathlib
import subprocess
import sys
import tarfile
import zipfile

path = pathlib.Path(sys.argv[1])
kind = sys.argv[2]
payload = b"liquid archive fixture\n"
if kind == "7z" or (kind == "password" and os.name == "nt"):
    lib = c.CDLL(os.path.join(os.environ["SystemRoot"], "System32", "archiveint.dll")
                 if os.name == "nt" else "libarchive.so.13")
    ptr, text, integer, size = c.c_void_p, c.c_char_p, c.c_int, c.c_size_t
    def call(name, result, args, *values):
        func = getattr(lib, name)
        func.restype, func.argtypes = result, args
        return func(*values)
    writer = call("archive_write_new", ptr, [])
    if kind == "password":
        assert call("archive_write_set_format_zip", integer, [ptr], writer) == 0
        assert call("archive_write_set_options", integer, [ptr,text], writer,b"zip:encryption=zipcrypt") == 0
        assert call("archive_write_set_passphrase", integer, [ptr,text], writer,b"fixture-only") == 0
    else:
        assert call("archive_write_set_format_7zip", integer, [ptr], writer) == 0
    if os.name == "nt":
        assert call("archive_write_open_filename_w", integer, [ptr,c.c_wchar_p], writer,str(path)) == 0
    else:
        assert call("archive_write_open_filename", integer, [ptr,text], writer,bytes(path)) == 0
    entry = call("archive_entry_new", ptr, [])
    call("archive_entry_set_pathname", None,[ptr,text],entry,b"note.txt")
    call("archive_entry_set_filetype",None,[ptr,integer],entry,0o100000)
    call("archive_entry_set_perm",None,[ptr,integer],entry,0o600)
    call("archive_entry_set_size",None,[ptr,c.c_int64],entry,len(payload))
    assert call("archive_write_header",integer,[ptr,ptr],writer,entry) == 0
    assert call("archive_write_data",c.c_ssize_t,[ptr,text,size],writer,payload,len(payload))==len(payload)
    assert call("archive_write_close",integer,[ptr],writer)==0
    call("archive_entry_free",None,[ptr],entry)
    assert call("archive_write_free",integer,[ptr],writer)==0
elif kind == "password":
    source = path.parent / "note.txt"
    source.write_bytes(payload)
    # Only a fixed, synthetic fixture token is used when creating this archive.
    subprocess.run(["/usr/bin/zip", "-q", "-j", "-P", "fixture-only", path, source], check=True)
elif kind == "zip":
    with zipfile.ZipFile(path,"w",compression=zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("note.txt",payload)
else:
    with tarfile.open(path,"w:gz",format=tarfile.PAX_FORMAT) as archive:
        entry = tarfile.TarInfo("note.txt")
        if kind == "parent":
            entry.name = "../outside.txt"
        elif kind == "device":
            entry.name = "LPT².txt"
        elif kind == "stream":
            entry.name = "note.txt:hidden"
        elif kind == "symlink":
            entry.type, entry.linkname = tarfile.SYMTYPE, "note.txt"
        elif kind == "hardlink":
            entry.type, entry.linkname = tarfile.LNKTYPE, "note.txt"
        elif kind == "ratio":
            payload = bytes(3 << 20)
        elif kind == "entries":
            archive.addfile(tarfile.TarInfo("other.txt"))
        elif kind != "tar":
            raise ValueError("unknown fixture")
        entry.size = len(payload) if entry.isreg() else 0
        archive.addfile(entry, io.BytesIO(payload) if entry.size else None)
