"""Build an official Kernel archive on Apple Silicon or an x86_64 Linux Docker host."""
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BINS = ("tekes-supervisor", "tekes-worker", "tekes-helper", "tekes-workspace-service")
REPOSITORY = "https://github.com/TekesApps/TekesKernel.git"


def output(*command):
    return subprocess.check_output(command, text=True).strip()


def main(version, revision, destination):
    os.chdir(ROOT)
    if output("git", "rev-parse", "HEAD") != revision or output("git", "status", "--porcelain"):
        sys.exit("Expected a clean checkout of the requested revision")
    if tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"] != version:
        sys.exit("Requested version differs from Cargo.toml")
    rust = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
    env = dict(os.environ, TEKES_SOURCE_REVISION=revision, TEKES_SELECTED_BUILD=version)
    host = (platform.system(), platform.machine())
    if host == ("Darwin", "arm64"):
        target, suffix, arch = "aarch64-apple-darwin", "macos-arm64", "Mach-O 64-bit executable arm64"
        prefix = []
    elif host == ("Linux", "x86_64"):
        target, suffix, arch = "x86_64-unknown-linux-gnu", "linux-x86_64", "ELF 64-bit"
        prefix = ["docker", "run", "--rm", "-v", f"{ROOT}:/src", "-w", "/src",
                  "-e", "TEKES_SOURCE_REVISION", "-e", "TEKES_SELECTED_BUILD",
                  "-e", "RUSTUP_TOOLCHAIN=1.95.0", "rust:1.95.0-bullseye"]
    else:
        sys.exit(f"Unsupported build host {host}")
    if output(*prefix, "rustc", "--version").split()[1] != rust:
        sys.exit("Unexpected rustc version")
    subprocess.run([*prefix, "cargo", "build", "--locked", "--release", "-j3",
                    "--target", target, "--target-dir", "target",
                    "-p", "tekes-supervisor", "-p", "tekes-worker", "-p", "tools",
                    "-p", "workspace-service", *(arg for name in BINS for arg in ("--bin", name))],
                   check=True, env=env)
    binaries = ROOT / "target" / target / "release"
    build = {"profile": "release", "target": target, "rustc": rust}
    manifest = {}
    for name in BINS:
        path = binaries / name
        description = output("file", "-b", path)
        if arch not in description or (suffix == "linux-x86_64" and "x86-64" not in description):
            sys.exit(f"Unexpected architecture for {name}: {description}")
        if suffix == "macos-arm64":
            subprocess.run(["codesign", "--verify", "--strict", path], check=True)
            build["codesign"] = "linker ad-hoc verified; not notarized"
        manifest[name] = {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                          "size": path.stat().st_size}
    identity = json.loads(output(binaries / "tekes-supervisor", "--describe-build"))
    if identity["version"] != version or identity["source_revision"] != revision:
        sys.exit("Supervisor build identity mismatch")
    kernel = {"format": 1, "repository": REPOSITORY, "tag": f"v{version}",
              "version": version, "revision": revision, "protocolVersion": 4}
    provenance = {"format": 1, "kernel": kernel, "binaries": manifest, "build": build}
    payload = (json.dumps(provenance, indent=2) + "\n").encode()
    destination.mkdir(parents=True, exist_ok=True)
    archive = destination / f"TekesKernel-{version}-{suffix}.tar.gz"
    with tarfile.open(archive, "x:gz") as bundle:
        for name in BINS:
            bundle.add(binaries / name, f"BuiltInKernel/{name}")
        info = tarfile.TarInfo("BuiltInKernel/BuildProvenance.json")
        info.size = len(payload)
        bundle.addfile(info, io.BytesIO(payload))
    with tarfile.open(archive) as bundle:
        if json.load(bundle.extractfile(info.name)) != provenance:
            sys.exit("Archive provenance mismatch")
        for name, expected in manifest.items():
            member = bundle.getmember(f"BuiltInKernel/{name}")
            digest = hashlib.sha256(bundle.extractfile(member).read()).hexdigest()
            if not member.mode & 0o111 or member.size != expected["size"] or digest != expected["sha256"]:
                sys.exit(f"Invalid archived executable {name}")
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_suffix(".gz.sha256").write_text(f"{checksum}  {archive.name}\n")
    print(archive, checksum)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit("Usage: package-kernel.py VERSION REVISION OUTPUT_DIRECTORY")
    main(sys.argv[1], sys.argv[2], Path(sys.argv[3]).resolve())
