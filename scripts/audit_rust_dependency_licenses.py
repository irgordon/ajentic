#!/usr/bin/env python3
"""Verify the Rust locked registry dependency and license inventory."""
import hashlib
import json
import pathlib
import subprocess
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    lock = tomllib.loads((ROOT / "core/Cargo.lock").read_text())
    entries = json.loads((ROOT / "docs/contracts/rust-license-review.json").read_text())
    locked = {(p["name"], p["version"]): p for p in lock["package"] if "source" in p}
    reviewed = {(e["name"], e["version"]): e for e in entries}
    if set(locked) != set(reviewed) or len(reviewed) != len(entries):
        raise ValueError("every locked registry package requires exactly one review")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--manifest-path", str(ROOT / "core/Cargo.toml"), "--locked", "--format-version", "1"], text=True))
    installed = {(p["name"], p["version"]): p for p in metadata["packages"] if p["source"]}
    if set(installed) != set(locked):
        raise ValueError("metadata and lockfile registry packages disagree")
    for key, review in reviewed.items():
        package = installed[key]
        directory = pathlib.Path(package["manifest_path"]).parent
        license_name = review["license_file"]
        if pathlib.Path(license_name).name != license_name:
            raise ValueError("license file path must be a single filename")
        # Source layout: registry/src/<registry>/<crate>; archives are in registry/cache.
        archive = directory.parents[2] / "cache" / directory.parent.name / f"{key[0]}-{key[1]}.crate"
        if (locked[key]["source"] != package["source"]
                or package["license"] != review["declared_license"]
                or review["reviewed_license"] != "MIT"
                or "MIT" not in package["license"].split()
                or digest(directory / license_name) != review["license_sha256"]
                or locked[key]["checksum"] != review["crate_sha256"]
                or digest(archive) != review["crate_sha256"]):
            raise ValueError(f"dependency or license changed: {key}")
        print(f"{key[0]}@{key[1]}: MIT election and package digest verified")
    print(f"Rust dependency license inventory passed ({len(reviewed)}/{len(locked)})")

if __name__ == "__main__":
    main()
