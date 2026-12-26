from datetime import date
from pathlib import Path
import re
import sys

failures: list[str] = []

REQUIRED_FRONTMATTER_KEYS = {
    "truth_dimension",
    "authority_level",
    "mutation_path",
}

EXPECTED_DOCS_ANCHORS = {
    "docs/governance/GOVERNANCE.md": {
        "truth_dimension": "normative",
        "authority_level": "authoritative",
        "mutation_path": "governance_pr",
    },
    "docs/architecture/ARCHITECTURE.md": {
        "truth_dimension": "structural",
        "authority_level": "authoritative",
        "mutation_path": "architecture_pr",
    },
}

ROOT_EXPECTED = {
    "README.md": {
        "truth_dimension": "orientation",
        "authority_level": "non_authoritative",
        "mutation_path": "readme_update",
    },
    "AGENTS.md": {
        "truth_dimension": "navigation",
        "authority_level": "non_authoritative",
        "mutation_path": "agents_update",
    },
    "CHANGELOG.md": {
        "truth_dimension": "historical",
        "authority_level": "authoritative",
        "mutation_path": "changelog_entry",
    },
}

LOCATION_EXPECTED = [
    ("docs/governance/", "normative", "authoritative", "governance_pr"),
    ("docs/architecture/", "structural", "authoritative", "architecture_pr"),
    ("docs/changelog/", "historical", "authoritative", "changelog_entry"),
    ("docs/roadmap/", "planned", None, "roadmap_update"),
    ("docs/operations/", "orientation", "advisory", "readme_update"),
    ("docs/releases/", "orientation", "advisory", "readme_update"),
    ("docs/wiki/", "orientation", "advisory", "readme_update"),
    ("docs/examples/", "example", "non_authoritative", "example_update"),
    ("checklists/", "procedural", "authoritative", "checklist_revision"),
]

OPERATIONS_PROCEDURAL_NAME_MARKERS = (
    "template",
    "checklist",
)

CHANGELOG_VERSION_HEADING = re.compile(
    r"^## v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r" - ([0-9]{4}-[0-9]{2}-[0-9]{2})(?: - .+)?$"
)

CHANGELOG_FUTURE_PATTERNS = [
    r"\bplanned next\b",
    r"\bfuture plan\b",
    r"\bcoming soon\b",
    r"\bto be implemented\b",
    r"\bnext phase will\b",
]

ROADMAP_COMPLETION_PATTERNS = [
    r"\bstatus:\s*complete\b",
    r"\bcompleted on\b",
    r"\bwas completed\b",
    r"\bhas been completed\b",
    r"\bshipped\b",
    r"\breleased in v",
]

GOVERNANCE_STATUS_PATTERNS = [
    r"\bstatus:\s*(complete|in progress|pending|done)\b",
    r"\bcurrently implemented\b",
    r"\bphase\s+\d+\s+is\s+complete\b",
]

ARCHITECTURE_HISTORY_OR_PLAN_PATTERNS = [
    r"\bstatus:\s*(complete|in progress|pending|done)\b",
    r"\bcompleted on\b",
    r"\bwas completed\b",
    r"\bhas been completed\b",
    r"\bnext phase will\b",
    r"\bplanned phase\b",
]

README_AUTHORITY_PATTERNS = [
    r"\brequired mutation path\b",
    r"\bgovernance_pr\b",
    r"\barchitecture_pr\b",
    r"\bschema_change\b",
    r"\bchecklist_revision\b",
]

AGENTS_MONOLITH_PATTERNS = [
    r"\bfull governance\b",
    r"\bphase-by-phase implementation\b",
    r"\bprovider-specific instructions\b",
    r"\blong prompt library\b",
]


AGENTS_MAX_LINES = 60
AGENTS_MAX_WORDS = 500
AGENTS_MAX_PURPOSE_WORDS = 20
AGENTS_NAVIGATION_HEADER = [
    "# AGENTS.md",
    "This file is non-authoritative. Follow the applicable sources below.",
    "## Sources",
    "| Source | Purpose |",
    "| --- | --- |",
]
AGENTS_REQUIRED_SOURCES = {
    "docs/governance/GOVERNANCE.md",
    "docs/governance/phase-execution-contract.md",
    "docs/architecture/ARCHITECTURE.md",
    "docs/roadmap/phase-map.md",
    "checklists/current-phase.md",
    "CHANGELOG.md",
    "schemas/",
    ".github/instructions/",
}
AGENTS_SOURCE_ROW = re.compile(r"^\| `([^`]+)` \| ([^|]+) \|$")
AGENTS_LOCAL_PATH = re.compile(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*/?")
AGENTS_SCOPED_REFERENCE = re.compile(r"\bphase[\s_-]+\d+|\bv\d+\.\d+(?:\.\d+)?\b", re.IGNORECASE)


def fail(message: str) -> None:
    failures.append(message)


def is_git_path(path: Path) -> bool:
    return ".git" in path.parts


def is_github_instruction_path(path: Path) -> bool:
    return (
        len(path.parts) >= 3
        and path.parts[0] == ".github"
        and path.parts[1] == "instructions"
        and path.name.endswith(".instructions.md")
    )


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="strict")


def parse_frontmatter(path: Path) -> dict[str, str]:
    lines = read_text(path).splitlines()
    if not lines or lines[0].strip() != "---":
        return {}

    data: dict[str, str] = {}
    for line in lines[1:]:
        if line.strip() == "---":
            return data
        if ":" in line:
            key, value = line.split(":", 1)
            data[key.strip()] = value.strip().strip('"').strip("'")

    return {}


def body_text(path: Path) -> str:
    lines = read_text(path).splitlines()
    if lines and lines[0].strip() == "---":
        for index, line in enumerate(lines[1:], start=1):
            if line.strip() == "---":
                return "\n".join(lines[index + 1 :])

    return "\n".join(lines)


def check_expected_frontmatter(path: Path, expected: dict[str, str]) -> None:
    fm = parse_frontmatter(path)
    if not fm:
        fail(f"{path}: missing required frontmatter")
        return

    missing = REQUIRED_FRONTMATTER_KEYS - set(fm)
    for key in sorted(missing):
        fail(f"{path}: missing frontmatter key '{key}'")

    for key, value in expected.items():
        if fm.get(key) != value:
            fail(f"{path}: expected {key}: {value}, found {fm.get(key)!r}")


def check_patterns(path: Path, patterns: list[str], message: str) -> None:
    text = body_text(path).lower()
    for pattern in patterns:
        if re.search(pattern, text):
            fail(f"{path}: {message}; matched pattern {pattern!r}")


def check_changelog(path: Path, *, active: bool) -> None:
    text = body_text(path)
    if re.search(r"\bunreleased\b", text, re.IGNORECASE):
        fail(f"{path}: unnumbered changelog placeholder is not allowed")

    if not active:
        return

    headings = [line for line in text.splitlines() if re.match(r"^##\s", line)]
    if not headings:
        fail(f"{path}: at least one numbered changelog entry is required")
        return

    previous: tuple[int, ...] | None = None
    for heading in headings:
        match = CHANGELOG_VERSION_HEADING.fullmatch(heading)
        if match is None:
            fail(f"{path}: expected three-part version and date, found {heading!r}")
            continue
        version = tuple(int(part) for part in match.groups()[:3])
        if previous is not None and version >= previous:
            fail(f"{path}: changelog versions must be unique and strictly descending: {heading!r}")
        previous = version
        try:
            date.fromisoformat(match.group(4))
        except ValueError:
            fail(f"{path}: invalid changelog date: {heading!r}")


def check_agents_navigation(path: Path) -> None:
    text = read_text(path)
    if len(text.splitlines()) > AGENTS_MAX_LINES:
        fail(f"{path}: navigation contract exceeds {AGENTS_MAX_LINES} physical lines")
    if len(text.split()) > AGENTS_MAX_WORDS:
        fail(f"{path}: navigation contract exceeds {AGENTS_MAX_WORDS} words")

    lines = [line for line in body_text(path).splitlines() if line.strip()]
    prefix_length = len(AGENTS_NAVIGATION_HEADER)
    if lines[:prefix_length] != AGENTS_NAVIGATION_HEADER:
        fail(f"{path}: expected navigation title, declaration, Sources heading, and table header")
        return

    sources: set[str] = set()
    for line in lines[prefix_length:]:
        row = AGENTS_SOURCE_ROW.fullmatch(line)
        if row is None:
            fail(f"{path}: only source table rows are allowed; found {line!r}")
            continue

        source, purpose = row.groups()
        if source in sources:
            fail(f"{path}: duplicate navigation source {source!r}")
        sources.add(source)
        check_agents_source(path, source, purpose)

    for missing in sorted(AGENTS_REQUIRED_SOURCES - sources):
        fail(f"{path}: missing required navigation source {missing!r}")


def check_agents_source(path: Path, source: str, purpose: str) -> None:
    parts = source.rstrip("/").split("/")
    if not AGENTS_LOCAL_PATH.fullmatch(source) or any(part in {".", "..", ".git"} for part in parts):
        fail(f"{path}: navigation source must be a repository-relative path: {source!r}")
        return

    target = Path(source)
    if not target.resolve().is_relative_to(Path.cwd().resolve()):
        fail(f"{path}: navigation source escapes repository: {source!r}")
    elif source.endswith("/") and not target.is_dir():
        fail(f"{path}: navigation source directory does not exist: {source!r}")
    elif not source.endswith("/") and not target.is_file():
        fail(f"{path}: navigation source file does not exist: {source!r}")

    if not purpose.strip() or len(purpose.split()) > AGENTS_MAX_PURPOSE_WORDS:
        fail(f"{path}: navigation purpose must be 1 to {AGENTS_MAX_PURPOSE_WORDS} words: {source!r}")
    if AGENTS_SCOPED_REFERENCE.search(source) or AGENTS_SCOPED_REFERENCE.search(purpose):
        fail(f"{path}: phase-specific or release-version navigation content is not allowed: {source!r}")


def expected_for_operations_doc(path_text: str) -> dict[str, str]:
    name = Path(path_text).name.lower()

    if any(marker in name for marker in OPERATIONS_PROCEDURAL_NAME_MARKERS):
        return {
            "truth_dimension": "procedural",
            "authority_level": "advisory",
            "mutation_path": "checklist_revision",
        }

    return {
        "truth_dimension": "orientation",
        "authority_level": "advisory",
        "mutation_path": "readme_update",
    }


def expected_frontmatter_for_path(path_text: str) -> dict[str, str] | None:
    if path_text in EXPECTED_DOCS_ANCHORS:
        return EXPECTED_DOCS_ANCHORS[path_text]

    if path_text in ROOT_EXPECTED:
        return ROOT_EXPECTED[path_text]

    if path_text.startswith("docs/operations/"):
        return expected_for_operations_doc(path_text)

    for prefix, truth_dimension, authority_level, mutation_path in LOCATION_EXPECTED:
        if path_text.startswith(prefix):
            expected = {
                "truth_dimension": truth_dimension,
                "mutation_path": mutation_path,
            }
            if authority_level:
                expected["authority_level"] = authority_level
            return expected

    return None


markdown_files = [
    path
    for path in Path(".").rglob("*.md")
    if not is_git_path(path) and not is_github_instruction_path(path)
]

if Path("GOVERNANCE.md").exists():
    fail("GOVERNANCE.md must live at docs/governance/GOVERNANCE.md, not repository root")
if Path("ARCHITECTURE.md").exists():
    fail("ARCHITECTURE.md must live at docs/architecture/ARCHITECTURE.md, not repository root")
if not Path("AGENTS.md").is_file():
    fail("Missing navigation contract: AGENTS.md")
if Path("PHASE_MAP.md").exists():
    fail("PHASE_MAP.md must live under docs/roadmap/, not repository root")

for anchor, expected in EXPECTED_DOCS_ANCHORS.items():
    path = Path(anchor)
    if not path.is_file():
        fail(f"Missing docs anchor: {anchor}")
    else:
        check_expected_frontmatter(path, expected)

for root_file, expected in ROOT_EXPECTED.items():
    path = Path(root_file)
    if path.is_file():
        check_expected_frontmatter(path, expected)

for path in markdown_files:
    path_text = path.as_posix()
    fm = parse_frontmatter(path)

    expected = expected_frontmatter_for_path(path_text)
    requires_frontmatter = expected is not None

    if requires_frontmatter and not fm:
        fail(f"{path}: missing required frontmatter")
        continue

    if path_text.startswith("memory/"):
        fail(f"{path}: Markdown documentation must not live in memory/")

    if expected:
        missing = REQUIRED_FRONTMATTER_KEYS - set(fm)
        for key in sorted(missing):
            fail(f"{path}: missing frontmatter key '{key}'")

        for key, expected_value in expected.items():
            if fm.get(key) != expected_value:
                fail(f"{path}: expected {key}: {expected_value}, found {fm.get(key)!r}")

    if path_text == "CHANGELOG.md":
        check_patterns(path, CHANGELOG_FUTURE_PATTERNS, "changelog must not contain future planning language")
        check_changelog(path, active=True)

    if path_text.startswith("docs/changelog/"):
        check_changelog(path, active=False)

    if path_text.startswith("docs/roadmap/"):
        check_patterns(path, ROADMAP_COMPLETION_PATTERNS, "roadmap must not record completed work")

    if path_text.startswith("docs/governance/"):
        check_patterns(path, GOVERNANCE_STATUS_PATTERNS, "governance must not contain implementation status")

    if path_text.startswith("docs/architecture/"):
        check_patterns(
            path,
            ARCHITECTURE_HISTORY_OR_PLAN_PATTERNS,
            "architecture must not contain implementation status or roadmap planning",
        )

    if path_text == "README.md":
        if fm.get("authority_level") == "authoritative":
            fail(f"{path}: README must not be authoritative")
        check_patterns(path, README_AUTHORITY_PATTERNS, "README must remain orientation and not define governance")

    if path_text == "AGENTS.md":
        if fm.get("authority_level") == "authoritative":
            fail(f"{path}: AGENTS.md must not be authoritative")
        check_patterns(path, AGENTS_MONOLITH_PATTERNS, "AGENTS.md must remain a navigation contract")
        check_agents_navigation(path)

    if path_text.startswith("docs/examples/") and fm.get("authority_level") == "authoritative":
        fail(f"{path}: examples must not be authoritative")

if failures:
    for message in failures:
        print(f"::error::{message}")
    print(f"\nDocumentation boundary checks failed with {len(failures)} violation(s).")
    sys.exit(1)

print("Documentation boundary checks passed.")
