---
applyTo: "core/**/*.rs,tests/**/*.rs,ui/**/*.ts,ui/**/*.tsx,scripts/**/*.sh,scripts/**/*.py,scripts/**/*.mjs"
---

# Code style instructions

This file provides coding style guidance.

It is not governance.

## General

Prefer simple code over clever code.

Prefer small functions.

Prefer explicit names.

Avoid broad abstractions before there are repeated concrete cases.

Avoid hidden behavior.

Avoid implicit authority.

## Readability and control flow

Organize code for top-down reading. Put the main operation or public entry point before supporting implementation details where language conventions permit. Keep the primary execution path visible and each function at a consistent level of abstraction.

Prefer early returns and guard clauses over deep nesting. Extract named helpers when a function mixes responsibilities or its control flow becomes difficult to follow. Avoid deeply nested functions and callbacks. Prefer local, focused helpers before adding shared abstractions.

Use explicit names, typed boundaries, and clear error paths. Preserve existing public contracts and deterministic behavior during refactoring.

## File size and maintainability

Use 1,200 physical lines as the default maximum for handwritten source and test files. Treat this as a maintainability guardrail, not a target file size.

Split oversized files into cohesive modules or test suites by responsibility. Split oversized functions into focused helpers. Do not fragment code solely to satisfy a line count, compress formatting, or remove meaningful tests.

New handwritten files should stay within the limit. Existing oversized files should not grow without a documented, scope-specific justification in the review. Generated files and cohesive fixtures may require a justified exception. Do not hand-edit generated files to satisfy the limit.

Review changed files for line count, nesting, and responsibility boundaries. The existing repository validation and full check invoke `scripts/validate_source_size.py` for tracked Rust, TypeScript, Python, JavaScript module, and shell source and test files. The explicit reviewed exceptions in `scripts/source_size_exceptions.json` record exact physical line counts and reasons. Lower an exception when a file shrinks and remove it at or below 1,200 lines. New or increased exceptions require scope-specific Owner review; never increase a limit merely to pass CI. Untracked generated output is outside this check. Nesting, cohesion, and exception justification remain review judgments.

## Comments

Prefer clear code over explanatory comments. Comment only when needed to explain a non-obvious invariant, trust boundary, safety condition, compatibility constraint, or design decision.

Do not restate code, add long or decorative comments, preserve commented-out implementations, or add speculative implementation notes.

## Rust

Rust is the authoritative runtime surface.

Rust code should make authority boundaries explicit.

Use typed errors for rejection paths.

Do not hide policy failures behind generic errors.

Do not implement lifecycle, validation, ledger, replay, or memory decisions outside Rust authority paths.

Run `cargo fmt --manifest-path core/Cargo.toml` before running `cargo fmt --manifest-path core/Cargo.toml -- --check`.

## TypeScript

TypeScript is a visibility and operator-intent surface.

UI code must not create runtime authority.

UI code must not directly mutate state, memory, ledger, replay, policy, or validation results.

Generated types must not be hand-edited.

Use generated runtime validators from JSON Schema where the project provides them.

## Scripts

Bash is operator glue. Python and JavaScript support repository tooling and non-authoritative adapters.

Scripts should call Rust CLI behavior where runtime authority is required.

Scripts must not implement runtime policy or directly edit authoritative runtime data.

Operator wrappers must remain replaceable by direct Rust CLI invocation.

Local validation should use `./scripts/check.sh` when available.
