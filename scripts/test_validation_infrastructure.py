"""Regression checks for validation infrastructure, without release operations."""

import subprocess
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import reproducible_artifacts as artifacts
import check_ci_prerequisites as prerequisites

STRUCTURE_SCRIPT = Path(__file__).with_name("validate_structure.py").resolve()
DOCS_SCRIPT = Path(__file__).with_name("validate_docs.py").resolve()
ACTIONLINT = shutil.which("actionlint")
WORKFLOW_FIXTURE = """name: condition regression
on: workflow_dispatch
permissions:
  contents: read
jobs:
  validation:
    if: __CONDITION__
    runs-on: ubuntu-latest
    steps:
      - run: echo validation
"""


@unittest.skipUnless(ACTIONLINT, "actionlint is installed by the Actions Scripts job")
class WorkflowConditionTests(unittest.TestCase):
    def test_folded_expression_with_trailing_newline_is_rejected(self):
        result = lint_workflow(">\n      ${{ always() }}")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("if-cond", result.stdout + result.stderr)

    def test_stripped_folded_expression_is_accepted(self):
        result = lint_workflow(">-\n      ${{ always() }}")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


class StructureValidationTests(unittest.TestCase):
    def test_wiki_orientation_is_allowed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            (root / "docs/wiki").mkdir()
            (root / "docs/wiki/README.md").write_text(frontmatter("orientation"), encoding="utf-8")
            result = validate_structure(root)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_wiki_cannot_become_a_governance_surface(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            (root / "docs/wiki").mkdir()
            (root / "docs/wiki/README.md").write_text(frontmatter("normative"), encoding="utf-8")
            result = validate_structure(root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("is not allowed in this location", result.stdout)

    def test_os_metadata_does_not_block_structure_validation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            (root / ".DS_Store").write_bytes(b"finder metadata")
            (root / "docs/.DS_Store").write_bytes(b"finder metadata")
            (root / "docs/architecture/.DS_Store").write_bytes(b"finder metadata")
            result = validate_structure(root)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_untracked_generated_artifacts_remain_ignored(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            target = root / "core/target/debug/output.bin"
            target.parent.mkdir(parents=True)
            target.write_bytes(b"generated")
            result = validate_structure(root)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_tracked_generated_artifacts_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            for name in ("core/target/debug/output.bin", "ui/node_modules/pkg/index.js", "docs/.DS_Store"):
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(b"generated")
                subprocess.run(["git", "add", "-f", "--", name], cwd=root, check=True)
            result = validate_structure(root)
            self.assertNotEqual(result.returncode, 0)
            for name in ("core/target/debug/output.bin", "ui/node_modules/pkg/index.js", "docs/.DS_Store"):
                self.assertIn(f"{name}: generated or local-only", result.stdout)

    def test_missing_git_index_cannot_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            shutil.rmtree(root / ".git")
            result = validate_structure(root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Unable to inspect tracked generated paths", result.stdout)

    def test_parent_git_index_cannot_stand_in_for_repository_root(self):
        with tempfile.TemporaryDirectory() as directory:
            parent = Path(directory)
            subprocess.run(["git", "init", "--quiet"], cwd=parent, check=True)
            root = parent / "nested"
            root.mkdir()
            seed_repository(root)
            shutil.rmtree(root / ".git")
            result = validate_structure(root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("expected repository root", result.stdout)

    def test_unexpected_repository_files_still_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_repository(root)
            (root / "unexpected.txt").write_text("not OS metadata", encoding="utf-8")
            result = validate_structure(root)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("unexpected.txt", result.stdout)


class ChangelogValidationTests(unittest.TestCase):
    def test_numbered_entries_pass_in_descending_order(self):
        result = self.validate_changelog(
            "## v1.2.0 - 2026-12-26 - Feature\n\n## v1.1.9 - 2026-12-25\n\n"
            "## v0.193.0 - 2026-06-10\n"
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_versionless_heading_is_rejected(self):
        self.assert_rejected("## Maintenance\n", "expected three-part version and date")

    def test_placeholder_is_rejected_in_any_case(self):
        for value in ("Unreleased", "unRELEASED"):
            with self.subTest(value=value):
                self.assert_rejected(f"## {value}\n", "unnumbered changelog placeholder")

    def test_placeholder_is_rejected_in_archive(self):
        result = self.validate_changelog("## v1.2.0 - 2026-12-26\n", archive="## Unreleased\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("unnumbered changelog placeholder", result.stdout)

    def test_legacy_archived_phase_is_preserved(self):
        result = self.validate_changelog("## v1.2.0 - 2026-12-26\n", archive="## v0.0.56.5 - 2026-05-04\n")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_four_part_or_leading_zero_version_is_rejected(self):
        for version in ("v0.0.197.2", "v1.02.0"):
            with self.subTest(version=version):
                self.assert_rejected(f"## {version} - 2026-12-26\n", "expected three-part version and date")

    def test_invalid_date_is_rejected(self):
        self.assert_rejected("## v1.2.0 - 2026-02-30\n", "invalid changelog date")

    def test_duplicate_or_ascending_versions_are_rejected(self):
        for lower in ("v1.2.0", "v1.2.1"):
            with self.subTest(lower=lower):
                self.assert_rejected(
                    f"## v1.2.0 - 2026-12-26\n\n## {lower} - 2026-12-25\n",
                    "unique and strictly descending",
                )

    def test_empty_history_is_rejected(self):
        self.assert_rejected("# Changelog\n", "at least one numbered changelog entry")

    def assert_rejected(self, content, diagnostic):
        result = self.validate_changelog(content)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(diagnostic, result.stdout)

    def validate_changelog(self, content, archive=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_navigation_repository(root)
            (root / "AGENTS.md").write_text(valid_navigation(), encoding="utf-8")
            (root / "CHANGELOG.md").write_text(changelog_frontmatter() + "\n" + content, encoding="utf-8")
            if archive is not None:
                target = root / "docs/changelog/archive.md"
                target.parent.mkdir()
                target.write_text(changelog_frontmatter() + "\n" + archive, encoding="utf-8")
            return subprocess.run(
                [sys.executable, str(DOCS_SCRIPT)], cwd=root,
                capture_output=True, text=True, timeout=15,
            )


class NavigationValidationTests(unittest.TestCase):
    def test_compact_navigation_index_passes(self):
        result = self.validate_navigation(valid_navigation())
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_missing_navigation_contract_fails(self):
        result = self.validate_navigation(None)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Missing navigation contract: AGENTS.md", result.stdout)

    def test_line_budget_rejects_excessive_blank_lines(self):
        self.assert_navigation_rejected(valid_navigation() + "\n" * 70, "exceeds 60 physical lines")

    def test_word_budget_rejects_large_payload(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `README.md` | " + "word " * 501 + "|\n",
            "exceeds 500 words",
        )

    def test_extra_instruction_section_is_rejected(self):
        self.assert_navigation_rejected(
            valid_navigation() + "\n## Release reminders\n\n- Execute release.\n",
            "only source table rows are allowed",
        )

    def test_navigation_declaration_cannot_be_replaced(self):
        content = valid_navigation().replace(
            "This file is non-authoritative. Follow the applicable sources below.",
            "This file defines policy.",
        )
        self.assert_navigation_rejected(content, "expected navigation title")

    def test_required_anchor_cannot_be_omitted(self):
        content = valid_navigation().replace("| `schemas/` | Contract truth. |\n", "")
        self.assert_navigation_rejected(content, "missing required navigation source 'schemas/'")

    def test_duplicate_source_is_rejected(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `schemas/` | Repeated source. |\n",
            "duplicate navigation source",
        )

    def test_nonexistent_source_is_rejected(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `docs/missing.md` | Missing document. |\n",
            "navigation source file does not exist",
        )

    def test_absolute_and_traversal_paths_are_rejected(self):
        for source in ("/etc/passwd", "docs/../README.md", ".git/config", "https://example.com"):
            with self.subTest(source=source):
                self.assert_navigation_rejected(
                    valid_navigation() + f"| `{source}` | Invalid source. |\n",
                    "navigation source must be a repository-relative path",
                )

    def test_directory_requires_trailing_slash(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `schemas` | Contract truth. |\n",
            "navigation source file does not exist",
        )

    def test_phase_and_release_specific_purposes_are_rejected(self):
        for purpose in ("Phase 193 instructions.", "v1.0.0 release instructions."):
            with self.subTest(purpose=purpose):
                content = valid_navigation() + f"| `README.md` | {purpose} |\n"
                self.assert_navigation_rejected(content, "phase-specific or release-version")

    def test_overlong_source_purpose_is_rejected(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `README.md` | " + "word " * 21 + "|\n",
            "navigation purpose must be 1 to 20 words",
        )

    def test_phase_specific_source_path_is_rejected(self):
        self.assert_navigation_rejected(
            valid_navigation() + "| `docs/phase-193.md` | Phase evidence. |\n",
            "phase-specific or release-version",
            extra_path="docs/phase-193.md",
        )

    def test_source_cannot_escape_through_symlink(self):
        with tempfile.TemporaryDirectory() as outside:
            target = Path(outside) / "outside.md"
            target.write_text("outside repository", encoding="utf-8")
            result = self.validate_navigation(
                valid_navigation() + "| `outside.md` | Outside file. |\n",
                symlink_target=target,
            )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("navigation source escapes repository", result.stdout)

    def assert_navigation_rejected(self, content, diagnostic, **kwargs):
        result = self.validate_navigation(content, **kwargs)
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(diagnostic, result.stdout)

    def validate_navigation(self, content, extra_path=None, symlink_target=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            seed_navigation_repository(root)
            if content is not None:
                (root / "AGENTS.md").write_text(content, encoding="utf-8")
            if extra_path:
                (root / extra_path).write_text("source", encoding="utf-8")
            if symlink_target:
                (root / "outside.md").symlink_to(symlink_target)
            return subprocess.run(
                [sys.executable, str(DOCS_SCRIPT)], cwd=root,
                capture_output=True, text=True, timeout=15,
            )


class ArtifactProcessTests(unittest.TestCase):
    def test_build_environment_bounds_dependency_fetches(self):
        env = artifacts.deterministic_environment(Path("/tmp/fixture"), "1")
        self.assertEqual(env["npm_config_fetch_timeout"], "15000")
        self.assertEqual(env["npm_config_fetch_retries"], "1")
        self.assertEqual(env["npm_config_audit"], "false")

    def test_build_timeout_fails_with_actionable_diagnostic(self):
        timeout = subprocess.TimeoutExpired(["npm", "ci"], artifacts.NPM_INSTALL_TIMEOUT_SECONDS)
        with patch.object(artifacts.subprocess, "run", side_effect=timeout):
            with self.assertRaisesRegex(SystemExit, "command timed out"):
                artifacts.run(["npm", "ci"], Path("/tmp"), {})

    def test_dependency_install_has_a_shorter_timeout_than_compilation(self):
        self.assertLess(artifacts.command_timeout(["npm", "ci"]), artifacts.command_timeout(["cargo", "build"]))

    def test_failed_commands_propagate_failure(self):
        failure = subprocess.CalledProcessError(1, ["npm", "ci"])
        with patch.object(artifacts.subprocess, "run", side_effect=failure):
            with self.assertRaises(subprocess.CalledProcessError):
                artifacts.run(["npm", "ci"], Path("/tmp"), {})


class CiPrerequisiteTests(unittest.TestCase):
    def test_explicit_success_is_required_for_every_dependency(self):
        self.assertEqual(prerequisites.failed_prerequisites({"node24": {"result": "success"}}), [])

    def test_failed_skipped_cancelled_and_missing_results_block_the_gate(self):
        for result in ["failure", "skipped", "cancelled", "unknown", None]:
            with self.subTest(result=result):
                self.assertEqual(prerequisites.failed_prerequisites({"node24": {"result": result}}), ["node24"])

    def test_empty_or_malformed_dependency_evidence_fails_closed(self):
        for results in [{}, [], None]:
            with self.subTest(results=results), self.assertRaises(ValueError):
                prerequisites.failed_prerequisites(results)


def seed_repository(root):
    subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
    files = {
        "README.md": "orientation", "AGENTS.md": "navigation", "CHANGELOG.md": "historical",
        "docs/governance/GOVERNANCE.md": "normative",
        "docs/architecture/ARCHITECTURE.md": "structural",
    }
    for filename, dimension in files.items():
        target = root / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(frontmatter(dimension), encoding="utf-8")


def seed_navigation_repository(root):
    sources = {
        "README.md": ("orientation", "non_authoritative", "readme_update"),
        "docs/governance/GOVERNANCE.md": ("normative", "authoritative", "governance_pr"),
        "docs/governance/phase-execution-contract.md": ("normative", "authoritative", "governance_pr"),
        "docs/architecture/ARCHITECTURE.md": ("structural", "authoritative", "architecture_pr"),
        "docs/roadmap/phase-map.md": ("planned", "advisory", "roadmap_update"),
        "checklists/current-phase.md": ("procedural", "authoritative", "checklist_revision"),
        "CHANGELOG.md": ("historical", "authoritative", "changelog_entry"),
    }
    for filename, (dimension, authority, mutation) in sources.items():
        target = root / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(
            f"---\ntruth_dimension: {dimension}\nauthority_level: {authority}\nmutation_path: {mutation}\n---\n",
            encoding="utf-8",
        )
    (root / "schemas").mkdir()
    (root / ".github/instructions").mkdir(parents=True)
    (root / "CHANGELOG.md").write_text(
        changelog_frontmatter() + "\n## v1.0.0 - 2026-06-10\n", encoding="utf-8",
    )


def changelog_frontmatter():
    return "---\ntruth_dimension: historical\nauthority_level: authoritative\nmutation_path: changelog_entry\n---\n"


def valid_navigation():
    return """---
truth_dimension: navigation
authority_level: non_authoritative
mutation_path: agents_update
---

# AGENTS.md

This file is non-authoritative. Follow the applicable sources below.

## Sources

| Source | Purpose |
| --- | --- |
| `docs/governance/GOVERNANCE.md` | Normative truth. |
| `docs/governance/phase-execution-contract.md` | Execution contract. |
| `docs/architecture/ARCHITECTURE.md` | Structural truth. |
| `docs/roadmap/phase-map.md` | Planned truth. |
| `checklists/current-phase.md` | Active tasks. |
| `CHANGELOG.md` | Historical truth. |
| `schemas/` | Contract truth. |
| `.github/instructions/` | Agent guidance. |
"""


def frontmatter(dimension):
    return f"---\ntruth_dimension: {dimension}\nauthority_level: non_authoritative\nmutation_path: test\n---\n"


def validate_structure(root):
    return subprocess.run([sys.executable, str(STRUCTURE_SCRIPT)], cwd=root, capture_output=True, text=True, timeout=15)


def lint_workflow(condition):
    with tempfile.TemporaryDirectory() as directory:
        workflow = Path(directory) / "fixture.yml"
        workflow.write_text(WORKFLOW_FIXTURE.replace("__CONDITION__", condition), encoding="utf-8")
        return subprocess.run(
            [ACTIONLINT, "-shellcheck=", "-pyflakes=", str(workflow)],
            capture_output=True, text=True, timeout=15,
        )


if __name__ == "__main__":
    unittest.main()
