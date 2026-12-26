"""Check reproducibility pins on the repository's current workflow declarations."""

import re
import unittest
from pathlib import Path

WORKFLOW_DIR = Path(__file__).resolve().parents[1] / ".github/workflows"
RUNNER = "ubuntu-24.04"
RUST = "1.101.0"
PYTHON = "3.12.16"
ACTION_REF = re.compile(r"([\w.-]+/[\w.-]+)@([a-f0-9]{40})")


def workflow_pin_issues(source: str) -> list[str]:
    issues = []
    if "\njobs:\n" not in source:
        return ["Missing jobs block"]
    jobs = re.split(r"(?=^  [\w-]+:\n)", source.split("\njobs:\n", 1)[1], flags=re.M)
    for job in filter(str.strip, jobs):
        name = job.splitlines()[0].strip()
        runner = re.findall(r"^    runs-on:\s*(\S+)", job, re.M)
        if runner != [RUNNER]:
            issues.append(f"{name} requires {RUNNER}")
        steps = re.split(r"(?=^      - )", job, flags=re.M)
        python_ready = False
        for step in steps:
            refs = re.findall(r"^\s*(?:- )?uses:\s*(\S+)", step, re.M)
            for ref in refs:
                match = ACTION_REF.fullmatch(ref)
                if not match:
                    issues.append(f"{name} uses unpinned action {ref}")
                    continue
                action = match.group(1)
                if action == "dtolnay/rust-toolchain":
                    if f'toolchain: "{RUST}"' not in step or "components: rustfmt, clippy" not in step:
                        issues.append(f"{name} requires Rust {RUST} with rustfmt and clippy")
                elif action == "actions/setup-python":
                    python_ready = f'python-version: "{PYTHON}"' in step
                    if not python_ready:
                        issues.append(f"{name} requires Python {PYTHON}")
            if re.search(r"\bpython3\b|\./scripts/check\.sh", step) and not python_ready:
                issues.append(f"{name} invokes Python before exact setup")
    return issues


class WorkflowPinTests(unittest.TestCase):
    def test_all_workflows_use_reviewed_pinning_form(self):
        workflows = sorted(WORKFLOW_DIR.glob("*.yml"))
        self.assertTrue(workflows)
        refs = {}
        for path in workflows:
            source = path.read_text(encoding="utf-8")
            with self.subTest(workflow=path.name):
                self.assertEqual(workflow_pin_issues(source), [])
                for action, sha in ACTION_REF.findall(source):
                    self.assertEqual(refs.setdefault(action, sha), sha, action)

    def test_required_dependency_audits_are_unconditional(self):
        source = (WORKFLOW_DIR / "ci.yml").read_text(encoding="utf-8")
        jobs = dict((match.group(1), match.group(2)) for match in re.finditer(
            r"^  ([\w-]+):\n(.*?)(?=^  [\w-]+:\n|\Z)", source, re.M | re.S
        ))
        for job, step_name, requirements in (
            ("rust", "Audit locked Rust dependencies against fresh RustSec advisories",
             ("sha256sum --check", "--file", "--db", "--deny warnings")),
            ("schemas", "Audit locked npm dependencies including development dependencies",
             ("npm audit --prefix ui", "--include=dev", "--audit-level=low")),
        ):
            with self.subTest(job=job):
                self.assertRegex(jobs["full-check"], rf"(?m)^      - {job}$")
                steps = re.split(r"(?=^      - )", jobs[job], flags=re.M)
                audit = [step for step in steps if step.startswith(f"      - name: {step_name}\n")]
                self.assertEqual(len(audit), 1)
                self.assertNotRegex(audit[0], r"(?m)^        (if|continue-on-error):")
                for requirement in requirements:
                    self.assertIn(requirement, audit[0])

    def test_floating_action_and_runner_are_rejected(self):
        fixture = """name: fixture
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
"""
        issues = workflow_pin_issues(fixture)
        self.assertTrue(any("requires ubuntu" in issue for issue in issues))
        self.assertTrue(any("unpinned action" in issue for issue in issues))

    def test_python_invocation_without_pin_is_rejected(self):
        fixture = """name: fixture
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - run: python3 --version
"""
        self.assertIn("test: invokes Python before exact setup", workflow_pin_issues(fixture))

    def test_rust_action_without_exact_toolchain_is_rejected(self):
        fixture = """name: fixture
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: dtolnay/rust-toolchain@0000000000000000000000000000000000000000
        with:
          toolchain: stable
"""
        self.assertTrue(any("requires Rust" in issue for issue in workflow_pin_issues(fixture)))


if __name__ == "__main__":
    unittest.main()
