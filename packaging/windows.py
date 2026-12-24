#!/usr/bin/env python3
"""Create a per-user x64 MSI and portable ZIP, or just the ZIP without WiX."""

import argparse
import hashlib
import os
import re
import shutil
import struct
import subprocess
import tempfile
import tomllib
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path
from uuid import NAMESPACE_URL, uuid5

from stage import DESKTOP, HEADLESS, SOURCE, copy, copy_platform_inventory

WIX = "http://schemas.microsoft.com/wix/2006/wi"
PORTABLE_MARKER = b"Liquid portable v1\n"


def portable_guide(flavor, version):
    desktop = flavor == "desktop"
    start_es = "Abre liquid-desktop.exe.\n" if desktop else ""
    start_en = (
        "Open liquid-desktop.exe. To start in English, run\n"
        ".\\liquid-desktop.exe --lang en from PowerShell.\n"
        if desktop else ""
    )
    browser_es = (
        "Las extensiones opcionales están en bin\\extensions. Si registraste el host\n"
        "del navegador, retira la asociación desde Ajustes antes de moverlo o actualizarlo.\n"
        if desktop else ""
    )
    browser_en = (
        "Optional extensions are in bin\\extensions. If you registered the browser\n"
        "host, remove its association in Settings before moving or updating Liquid.\n"
        if desktop else ""
    )
    guide = fr"""Liquid Portable {version}   /   Windows x64   /   {flavor}

Español
Extrae todo el ZIP en una carpeta local privada con permiso de escritura.
Conserva la carpeta bin junto a los lanzadores.
{start_es}
Desde PowerShell en esta carpeta, prueba .\liquid.exe tui o .\liquid.exe --help.
Liquid guarda la cola de cada perfil en data\profiles.
Al cerrar un cliente, el servicio sigue activo para terminar las descargas.

{browser_es}Para trasladar o actualizar Liquid, cierra los clientes y detén cada perfil.
Usa .\liquid.exe daemon-stop para el predeterminado y
.\liquid.exe --profile NOMBRE daemon-stop para los demás. Guarda una copia de
data. Si cambias de ubicación, mueve la carpeta completa. Los destinos
mantienen sus rutas originales. Para actualizar, sustituye bin y los
lanzadores juntos, conservando data. Consulta bin\docs\PORTABLE.md.
Las funciones opcionales se explican en bin\docs\AUXILIARES-WINDOWS.md.

English
Extract the entire ZIP to a private, writable local folder.
Keep the bin folder beside the launchers.
{start_en}
In PowerShell here, try .\liquid.exe --lang en tui or .\liquid.exe --lang en --help.
Liquid stores each profile's queue in data\profiles.
Closing a client leaves the service running to finish transfers.

{browser_en}Before moving or updating Liquid, close the clients and stop each profile.
Use .\liquid.exe daemon-stop for the default profile and
.\liquid.exe --profile NAME daemon-stop for others. Back up data.
To relocate, move the entire folder. Download destinations keep their paths.
To update, extract the new ZIP separately. Keep data where it is and replace
bin, the launchers and README.txt together. If you change accounts or PCs,
set up browser integration again and unlock saved tokens with your passphrase.
See bin\docs\PORTABLE.md and bin\docs\AUXILIARES-WINDOWS.md for more details.
"""
    return guide.replace("\n", "\r\n").encode("utf-8-sig")


def pe(path):
    with path.open("rb") as f:
        header = f.read(64)
        if len(header) == 64 and header[:2] == b"MZ":
            f.seek(struct.unpack_from("<I", header, 60)[0])
            image = f.read(94)
            if (
                len(image) == 94
                and image[:6] == b"PE\0\0\x64\x86"
                and image[24:26] == b"\x0b\x02"
                and struct.unpack_from("<H", image, 22)[0] & 0x2002 == 2
            ):
                return struct.unpack_from("<H", image, 92)[0]  # PE subsystem
    raise ValueError(f"expected an x86-64 PE32+ executable: {path}")


def native_launchers(work, args):
    """Compile small entry points with the repository's pinned Rust toolchain."""
    if os.name != "nt" or args.target != "x86_64-pc-windows-msvc":
        raise ValueError("provide --launcher when cross-compiling")
    flags = [
        "rustc", "--edition", "2024", "--target", args.target, "-C", "opt-level=s",
        "-C", "target-feature=+crt-static", "-C", "strip=symbols",
        "-C", "panic=abort", "-C", "link-arg=/Brepro",
        "packaging/windows-portable.rs",
    ]
    if args.icon:
        # Keep paths inside the RC file literal and independent of local code pages.
        copy(args.icon, work / "liquid.ico", 0o644)
        (work / "liquid.rc").write_text('1 ICON "liquid.ico"\n', encoding="ascii")
        subprocess.run(
            ["rc.exe", "/nologo", "/fo", "liquid.res", "liquid.rc"],
            cwd=work, check=True, timeout=60,
        )
        flags.extend(["-C", "link-arg=" + str(work / "liquid.res")])
    console = work / "console.exe"
    subprocess.run([*flags, "-o", console], cwd=SOURCE, check=True, timeout=120)
    gui = None
    if args.flavor == "desktop":
        gui = work / "desktop.exe"
        subprocess.run(
            [*flags, "--cfg", "liquid_desktop", "-o", gui],
            cwd=SOURCE, check=True, timeout=120,
        )
    return console, gui


def write_portable(archive, root, tools, launchers, args):
    console, gui = launchers
    if pe(console) != 3 or (gui and pe(gui) != 2):
        raise ValueError("expected a console launcher and a Windows GUI desktop launcher")
    with zipfile.ZipFile(archive, "x") as zipped:
        def add(name, source):
            # ZipInfo's fixed timestamp keeps identical inputs reproducible.
            info = zipfile.ZipInfo(name)
            info.create_system = 0
            info.external_attr = 0x20
            info.compress_type = zipfile.ZIP_DEFLATED
            with zipped.open(info, "w") as dst:
                if isinstance(source, bytes):
                    dst.write(source)
                else:
                    with source.open("rb") as src:
                        shutil.copyfileobj(src, dst, 1024 * 1024)

        add("README.txt", portable_guide(args.flavor, args.version))
        for name in tools:
            add(name + ".exe", gui if gui and name == "liquid-desktop" else console)
        add("bin/liquid.portable", PORTABLE_MARKER)
        add("bin/docs/PORTABLE.md", SOURCE / "docs/PORTABLE.md")
        for path in sorted(root.rglob("*")):
            if path.is_file():
                add("bin/" + path.relative_to(root).as_posix(), path)
    with archive.open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    archive.with_suffix(".zip.sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii")


def guid(value):
    return str(uuid5(NAMESPACE_URL, "org.liquid.download.packaging/" + value)).upper()


def msi_version(version):
    # ProductCode uses the exact text, but Windows Installer compares integers.
    # Never give one version two identities (e.g. 0.1.1 and 0.01.1).
    if re.fullmatch(r"[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,5}", version):
        fields = tuple(map(int, version.split(".")))
        canonical = ".".join(map(str, fields))
        if version == canonical and all(n <= limit for n, limit in zip(fields, (255, 255, 65535))):
            return fields
    raise ValueError("expected a canonical Windows Installer major.minor.build version")


def write_wix(root, flavor, version):
    msi_version(version)

    def tag(node, name, **attrs):
        return ET.SubElement(node, name, attrs)

    tree = ET.Element("Wix", xmlns=WIX)
    title = "Liquid" if flavor == "desktop" else "Liquid Headless"
    upgrade = guid("upgrade/" + flavor)
    product = tag(
        tree,
        "Product",
        Id=guid(f"product/{flavor}/{version}"),
        UpgradeCode=upgrade,
        Name=title,
        Manufacturer="Liquid contributors",
        Language="1033",
        Version=version,
    )
    tag(
        product, "Package", Id="*", InstallerVersion="500", Compressed="yes", InstallScope="perUser"
    )
    tag(product, "Media", Id="1", Cabinet="liquid.cab", EmbedCab="yes")
    tag(product, "Property", Id="MSIRESTARTMANAGERCONTROL", Value="DisableShutdown")
    tag(product, "Property", Id="MSIDISABLERMRESTART", Value="1")
    tag(product, "Property", Id="REBOOT", Value="ReallySuppress")
    update = tag(product, "Upgrade", Id=upgrade)
    tag(update, "UpgradeVersion", Maximum=version, IncludeMaximum="no", Property="OLDLIQUID")
    tag(
        update,
        "UpgradeVersion",
        Minimum=version,
        IncludeMinimum="no",
        OnlyDetect="yes",
        Property="NEWERLIQUID",
    )
    tag(
        product,
        "Condition",
        Message="Remove the newer Liquid package before installing an older build.",
    ).text = "Installed OR NOT NEWERLIQUID"
    # Removing the older package is part of our transaction. Without rollback
    # Windows Installer could leave the user with neither version on failure.
    tag(
        product,
        "Condition",
        Message="Updating Liquid requires Windows Installer rollback to be enabled.",
    ).text = "Installed OR NOT OLDLIQUID OR (NOT RollbackDisabled AND NOT DISABLEROLLBACK)"
    seq = tag(product, "InstallExecuteSequence")
    tag(seq, "RemoveExistingProducts", After="InstallInitialize")
    target = tag(product, "Directory", Id="TARGETDIR", Name="SourceDir")
    local = tag(target, "Directory", Id="LocalAppDataFolder")
    app = tag(local, "Directory", Id="INSTALLDIR", Name=title)
    # Type 51 assigns a directory property before costing. Do not claim the
    # shared Programs directory as ours or schedule its removal (ICE64).
    tag(
        product, "CustomAction", Id="SetLiquidDirectory", Property="INSTALLDIR",
        Value="[LocalAppDataFolder]Programs\\" + title,
    )
    for sequence in (seq, tag(product, "InstallUISequence")):
        tag(sequence, "Custom", Action="SetLiquidDirectory", Before="CostFinalize").text = (
            "NOT INSTALLDIR"
        )
    menu = tag(target, "Directory", Id="ProgramMenuFolder")
    feature = tag(product, "Feature", Id="Product", Title=title, Level="1")
    dirs = {root: app}
    for index, path in enumerate(sorted(root.rglob("*"))):
        name = path.relative_to(root).as_posix()
        parent = dirs[path.parent]
        if path.is_dir():
            dirs[path] = tag(parent, "Directory", Id=f"D{index}", Name=path.name)
            continue
        ident = f"C{index}"
        component = tag(parent, "Component", Id=ident, Guid=guid(f"{flavor}/{name}"), Win64="yes")
        tag(
            component,
            "File",
            Id=f"F{index}",
            Name=path.name,
            Source="payload/" + name,
        )
        # Per-user component state belongs in HKCU (Windows Installer ICE38).
        tag(
            component,
            "RegistryValue",
            Root="HKCU",
            Key="Software\\Liquid\\Packages\\" + flavor + "\\Files",
            Name=name,
            Type="string",
            Value=version,
            KeyPath="yes",
        )
        tag(feature, "ComponentRef", Id=ident)
    shortcut = tag(menu, "Component", Id="StartMenu", Guid=guid("menu/" + flavor), Win64="yes")
    # Windows Installer removes only these *empty* package directories, including
    # intermediate asset folders. Personal files prevent removal of their folder.
    for index, (folder, directory) in enumerate(dirs.items()):
        relative = folder.relative_to(root).as_posix()
        ident = f"OwnedFolder{index}"
        marker = tag(
            directory, "Component", Id=ident, Guid=guid(f"{flavor}/dir/{relative}"), Win64="yes"
        )
        tag(marker, "RemoveFolder", Id=f"Remove{index}", On="uninstall")
        tag(
            marker,
            "RegistryValue",
            Root="HKCU",
            Key="Software\\Liquid\\Packages\\" + flavor + "\\Directories",
            Name=relative,
            Type="string",
            Value=version,
            KeyPath="yes",
        )
        tag(feature, "ComponentRef", Id=ident)
    if flavor == "desktop":
        tag(
            shortcut,
            "Shortcut",
            Id="Desktop",
            Name="Liquid",
            Target="[INSTALLDIR]liquid-desktop.exe",
            WorkingDirectory="INSTALLDIR",
        )
    tag(
        shortcut,
        "Shortcut",
        Id="Terminal",
        Name=title + " Terminal",
        Target="[INSTALLDIR]liquid.exe",
        Arguments="tui",
        WorkingDirectory="INSTALLDIR",
    )
    tag(
        shortcut,
        "RegistryValue",
        Root="HKCU",
        Key="Software\\Liquid\\Packages\\" + flavor,
        Name="Version",
        Type="string",
        Value=version,
        KeyPath="yes",
    )
    tag(feature, "ComponentRef", Id="StartMenu")
    return ET.tostring(tree, encoding="utf-8", xml_declaration=True)


def make_msi(source, output, work, wixl):
    if os.name != "nt" or wixl:
        subprocess.run([wixl or "wixl", "-a", "x64", "-o", output, source], cwd=work, check=True)
        return
    tools = Path(os.environ.get("WIX", "")) / "bin"

    def native_tool(name):
        bundled = tools / (name + ".exe")
        if bundled.is_absolute() and bundled.is_file():
            return str(bundled)
        path = shutil.which(name + ".exe")
        if not path:
            raise ValueError(f"install WiX Toolset 3 and set WIX or PATH to locate {name}.exe")
        return path

    obj = work / "Liquid.wixobj"
    subprocess.run(
        [native_tool("candle"), "-nologo", "-arch", "x64", "-out", obj, source],
        cwd=work,
        check=True,
    )
    subprocess.run(
        [
            native_tool("light"),
            "-nologo",
            "-pdbout",
            work / "Liquid.wixpdb",
            "-out",
            output,
            obj,
        ],
        cwd=work,
        check=True,
    )


def build(args):
    args.output = args.output.absolute()
    if args.version is None:
        with (SOURCE / "Cargo.toml").open("rb") as manifest:
            args.version = tomllib.load(manifest)["workspace"]["package"]["version"]
    msi_version(args.version)
    if os.path.lexists(args.output):
        raise ValueError("use a new output directory")
    if args.icon and args.launcher:
        raise ValueError("--icon is only used to build native launchers")
    if args.desktop_launcher and (not args.launcher or args.flavor != "desktop"):
        raise ValueError("--desktop-launcher requires --launcher and --flavor desktop")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.output.parent) as tmp:
        work = Path(tmp)
        root = work / "payload"
        root.mkdir()
        tools = HEADLESS + (DESKTOP if args.flavor == "desktop" else ())
        for name in tools:
            binary = args.bins / (name + ".exe")
            pe(binary)
            copy(binary, root / binary.name, 0o755)
        for license in ("LICENSE-MIT", "LICENSE-APACHE"):
            copy(SOURCE / license, root / "licenses" / license, 0o644)
        if args.flavor == "desktop":
            (root / "extensions").mkdir()
            for browser in ("firefox", "chromium"):
                subprocess.run(
                    [
                        "node",
                        SOURCE / "apps/browser-extension/build.cjs",
                        browser,
                        root / "extensions" / browser,
                    ],
                    check=True,
                )
        for name in ("CLI.md", "liquid.1", "AUXILIARES-WINDOWS.md", "TERMINAL-WINDOWS.md"):
            copy(SOURCE / "docs" / name, root / "docs" / name, 0o644)
        if args.flavor == "desktop":
            copy(SOURCE / "docs/USO.md", root / "docs/USO.md", 0o644)
        if args.compliance:
            copy_platform_inventory(
                args.compliance,
                root / "compliance",
                [root / (tool + ".exe") for tool in tools],
                args.target,
                args.flavor,
            )
        result = work / "result"
        result.mkdir()
        basename = f"liquid-{args.flavor}-{args.version}-windows-x64"
        if not args.portable_only:
            wix = work / "liquid.wxs"
            wix.write_bytes(write_wix(root, args.flavor, args.version))
            make_msi(wix, result / (basename + ".msi"), work, args.wixl)
        launchers = (
            (args.launcher, args.desktop_launcher) if args.launcher else native_launchers(work, args)
        )
        write_portable(result / (basename + "-portable.zip"), root, tools, launchers, args)
        result.rename(args.output)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bins", type=Path, required=True)
    p.add_argument("--portable-only", action="store_true", help="create a ZIP without WiX")
    p.add_argument("--launcher", type=Path, help="prebuilt console launcher (required for cross builds)")
    p.add_argument("--desktop-launcher", type=Path, help="prebuilt Windows GUI launcher")
    p.add_argument("--icon", type=Path, help="ICO resource for native MSVC launchers")
    p.add_argument("--flavor", choices=("desktop", "headless"), required=True)
    p.add_argument("--version", help="defaults to the Cargo workspace version")
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--compliance", type=Path, help="reviewed inventory for these exact PE binaries")
    p.add_argument(
        "--target",
        choices=("x86_64-pc-windows-gnu", "x86_64-pc-windows-msvc"),
        default="x86_64-pc-windows-msvc" if os.name == "nt" else "x86_64-pc-windows-gnu",
        help="Rust target recorded in the optional inventory",
    )
    p.add_argument(
        "--wixl", help="override MSI compiler (defaults to native WiX 3 on Windows, wixl on Linux)"
    )
    build(p.parse_args())
