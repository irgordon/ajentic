#!/usr/bin/env bash
set -euo pipefail

# check.sh - Run deterministic non-mutating local validation checks.
# This script does not implement policy or mutate authoritative runtime state.
#
# CARGO_TARGET_DIR defaults outside the repository to prevent Cargo-generated
# target metadata from creating tracked working-tree drift during validation.

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/ajentic-check-target}"

echo "Checking Node.js security floor..."
node scripts/check_node_version.mjs
node scripts/test_check_node_version.mjs

require_clean_worktree() {
  local label="$1"

  if ! git diff --quiet -- .; then
    echo "::error::Working tree changed during ${label}."
    git diff --stat -- .
    exit 1
  fi

  if ! git diff --cached --quiet -- .; then
    echo "::error::Index changed during ${label}."
    git diff --cached --stat -- .
    exit 1
  fi
}

echo "Checking initial repository cleanliness..."
require_clean_worktree "initial validation setup"
echo "  repository clean"

echo "Running Python compile checks..."
PYTHONDONTWRITEBYTECODE=1 python3 -m py_compile \
  scripts/final_release_preflight.py \
  scripts/github_api_final_release.py \
  scripts/github_api_rc_publish.py \
  scripts/prepare_final_release_assets.py \
  scripts/prepare_rc_release_assets.py \
  scripts/rc_publication_preflight.py \
  scripts/release_candidate_bundle.py \
  scripts/reproducible_artifacts.py \
  scripts/validate_structure.py \
  scripts/validate_docs.py \
  scripts/validate_source_size.py \
  scripts/test_validation_source_size.py \
  scripts/test_validation_workflow_pins.py \
  scripts/validate_operator_intent_contract_map.py \
  scripts/check_ci_prerequisites.py \
  scripts/test_validation_infrastructure.py \
  scripts/check_help_pages.py
require_clean_worktree "Python compile checks"
echo "  Python OK"

echo "Running repository structure validation..."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_structure.py
echo "  structure OK"

echo "Running source size validation..."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_source_size.py
echo "  source size OK"

echo "Running documentation boundary validation..."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_docs.py
echo "  docs OK"

echo "Running local help page validation..."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_help_pages.py
echo "  help pages OK"

echo "Running schema validation..."
node scripts/test_validate_schemas.mjs
node scripts/validate_schemas.mjs
echo "  schemas OK"

echo "Auditing reviewed development dependency licenses..."
node scripts/test_audit_dependency_licenses.mjs
node scripts/audit_dependency_licenses.mjs
echo "  dependency license inventory OK"

echo "Running validation infrastructure regression tests..."
python3 -m unittest discover -s scripts -p 'test_validation_*.py'
echo "  validation infrastructure OK"

echo "Running operator intent contract map validation..."
PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_operator_intent_contract_map.py
echo "  operator intent contract map OK"

echo "Running shell script parse check..."
while IFS= read -r -d "" shell_file; do
  bash -n "$shell_file"
done < <(find scripts -type f -name "*.sh" -print0)
echo "  scripts OK"

echo "Running reproducible internal candidate artifact validation..."
python3 scripts/reproducible_artifacts.py --check
echo "  reproducible artifacts OK"

echo "Running internal checksum SBOM and provenance evidence validation..."
python3 scripts/reproducible_artifacts.py --check-evidence
echo "  internal integrity evidence OK"

echo "Running internal release-candidate bundle validation..."
python3 scripts/release_candidate_bundle.py --check
echo "  internal release-candidate bundle OK"

echo "Running RC publication local preflight..."
python3 scripts/prepare_rc_release_assets.py --check-local --rc-tag v1.0.0-rc.1
python3 scripts/rc_publication_preflight.py --check-local --rc-tag v1.0.0-rc.1
echo "  RC publication local preflight OK"

echo "Running final release local preflight..."
python3 scripts/prepare_final_release_assets.py --check
python3 scripts/final_release_preflight.py --check-local --final-tag v1.0.0 --source-rc-tag v1.0.0-rc.1
echo "  final release local preflight OK"

echo "Running Rust boundary lint self-tests..."
node scripts/test_rust_boundary_lint.mjs
echo "  Rust boundary lint self-tests OK"

echo "Running Rust boundary lint..."
node scripts/rust_boundary_lint.mjs
echo "  Rust boundary lint OK"

echo "Running UI validation..."
(
  cd ui
  npm run typecheck
  npm run lint
  npm run build
  rm -rf dist
  npm run test:api
)
echo "  UI validation OK"

echo "Running Rust formatting check..."
cargo fmt --manifest-path core/Cargo.toml -- --check
echo "  Rust formatting OK"

echo "Running Rust checks..."
cargo check --manifest-path core/Cargo.toml --all-targets
cargo test --manifest-path core/Cargo.toml --all-targets
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
echo "  Rust OK"

echo "Checking final repository cleanliness..."
require_clean_worktree "final validation"
echo "  repository clean"

echo "All checks passed."
