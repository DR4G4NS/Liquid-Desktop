#!/usr/bin/env python3
"""Sign a local MSI, verify its Authenticode chain, and save it to a new file."""

import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def sign(args):
    if (
        args.msi.suffix.lower() != ".msi"
        or args.output.suffix.lower() != ".msi"
        or not args.msi.is_file()
        or args.msi.is_symlink()
        or os.path.lexists(args.output)
    ):
        raise ValueError("provide an existing regular MSI and a new MSI output")
    with tempfile.TemporaryDirectory(dir=args.output.parent) as folder:
        signed = Path(folder) / "signed.msi"
        if args.thumbprint:
            if not re.fullmatch(r"[0-9A-Fa-f]{40}", args.thumbprint) or args.key or args.ca:
                raise ValueError("select a Windows certificate by its 40-hex SHA-1 identifier")
            shutil.copyfile(args.msi, signed)
            command = ["signtool", "sign", "/fd", "SHA256", "/s", "My", "/sha1", args.thumbprint]
            if args.timestamp:
                command.extend(["/tr", args.timestamp, "/td", "SHA256"])
            subprocess.run([*command, signed], check=True)
            subprocess.run(["signtool", "verify", "/pa", "/v", signed], check=True)
        else:
            if not args.key or not args.ca:
                raise ValueError(
                    "PEM signing needs --certs, --key and an independently trusted --ca"
                )
            command = [
                "osslsigncode",
                "sign",
                "-h",
                "sha256",
                "-certs",
                args.certs,
                "-key",
                args.key,
            ]
            if args.timestamp:
                command.extend(["-ts", args.timestamp])
            subprocess.run([*command, "-in", args.msi, "-out", signed], check=True)
            subprocess.run(
                ["osslsigncode", "verify", "-CAfile", args.ca, "-in", signed], check=True
            )
        # Expose only the checked file and never replace an earlier package.
        os.link(signed, args.output)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("msi", type=Path)
    p.add_argument("--output", required=True, type=Path)
    choice = p.add_mutually_exclusive_group(required=True)
    choice.add_argument(
        "--thumbprint", help="use an existing certificate in the Windows current user's My store"
    )
    choice.add_argument("--certs", type=Path, help="PEM certificate chain read by osslsigncode")
    p.add_argument("--key", type=Path, help="external PEM key read directly by osslsigncode")
    p.add_argument("--ca", type=Path, help="independent CA trust file for verification")
    p.add_argument("--timestamp", help="explicit RFC 3161 timestamping URL")
    sign(p.parse_args())
