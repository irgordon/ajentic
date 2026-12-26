"""Reject source-size regressions without changing runtime policy."""

import json
import subprocess
import sys
from pathlib import Path, PurePosixPath

LIMIT = 1200
ROOTS = {"core", "tests", "ui", "scripts"}
SUFFIXES = {".rs", ".ts", ".tsx", ".py", ".mjs", ".sh"}
EXCEPTIONS = Path("scripts/source_size_exceptions.json")


def tracked_sources(root: Path) -> list[str]:
    result = subprocess.run(
        ["git", "ls-files", "--cached", "-z", "--", *sorted(ROOTS)],
        cwd=root, check=True, stdout=subprocess.PIPE,
    )
    return sorted(
        name for name in result.stdout.decode("utf-8").split("\0")
        if name and PurePosixPath(name).suffix in SUFFIXES
    )


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate exception field: {key}")
        result[key] = value
    return result


def load_exceptions(root: Path) -> dict:
    data = json.loads(
        (root / EXCEPTIONS).read_text(encoding="utf-8"),
        object_pairs_hook=unique_object,
    )
    if not isinstance(data, dict):
        raise ValueError("Source size exceptions must be an object")
    for name, entry in data.items():
        if (
            not isinstance(entry, dict)
            or set(entry) != {"lines", "reason"}
            or type(entry["lines"]) is not int
            or entry["lines"] <= LIMIT
            or not isinstance(entry["reason"], str)
            or not entry["reason"].strip()
        ):
            raise ValueError(f"Invalid source size exception: {name}")
    return data


def physical_lines(path: Path) -> int:
    data = path.read_bytes()
    return data.count(b"\n") + int(bool(data) and not data.endswith(b"\n"))


def validate(root: Path, sources: list[str], exceptions: dict) -> list[str]:
    issues = []
    remaining = set(exceptions) - set(sources)
    for name in sorted(remaining):
        issues.append(f"{name}: stale exception; no tracked source")
    for name in sources:
        path = root / name
        if path.is_symlink() or not path.is_file():
            issues.append(f"{name}: expected a regular tracked source file")
            continue
        count = physical_lines(path)
        entry = exceptions.get(name)
        if entry is None:
            if count > LIMIT:
                issues.append(f"{name}: {count} lines exceeds {LIMIT}; split or justify exception")
            continue
        approved = entry["lines"]
        if count > approved:
            issues.append(f"{name}: {count} lines exceeds reviewed exception {approved}")
        elif count <= LIMIT:
            issues.append(f"{name}: {count} lines; remove obsolete exception")
        elif count < approved:
            issues.append(f"{name}: {count} lines; lower reviewed exception from {approved}")
    return issues


def main() -> int:
    root = Path.cwd()
    try:
        sources = tracked_sources(root)
        exceptions = load_exceptions(root)
        issues = validate(root, sources, exceptions)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Source size validation failed: {error}", file=sys.stderr)
        return 1

    for issue in issues:
        print(issue, file=sys.stderr)
    if issues:
        return 1
    print(f"Source size validation passed: {len(sources)} tracked files, {len(exceptions)} reviewed exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
