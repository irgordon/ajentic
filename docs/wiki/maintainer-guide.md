---
truth_dimension: orientation
authority_level: advisory
mutation_path: readme_update
---

# Maintainer Guide

[Documentation home](README.md) | [Developer checks](developer-guide.md) | [Capabilities and limits](capabilities-and-limits.md)

**Audience:** repository Owner, maintainers, and release stewards.
This guide is for the person maintaining `irgordon/ajentic`: reviewing changes,
keeping validation useful, updating dependencies deliberately, and preserving
release evidence. It explains existing policy; the normative rules remain in
[governance](../governance/GOVERNANCE.md).

## Authenticate as the Intended Account

The repository Owner is `irgordon`. Check the active GitHub CLI account without
printing a token:

```sh
gh auth status --hostname github.com
gh api user --jq .login
```

If that account is already stored, select it with
`gh auth switch --hostname github.com --user irgordon`. Otherwise use
`gh auth login --hostname github.com --git-protocol https --web` and complete
the browser sign-in yourself. An app connector, browser session, CLI, and Git
credential helper can use different accounts; verify the tool actually doing
the operation. Never paste tokens into chat, logs, issues, or repository files.

## Routine Maintenance

Review open PRs and Actions results, reproduce concrete failures, and keep the
documented user paths aligned with the actual interface. Check that new features
have a usable entry point, not merely a module or a status projection.

For changes to dependencies, schemas, workflows, or authority-bearing Rust,
review the negative cases as well as the happy path. Optional human review is
especially valuable for high-risk changes even though it is not a required gate.

Useful read-only commands:

```sh
gh pr list --repo irgordon/ajentic
gh run list --repo irgordon/ajentic --limit 10
git status --short --branch
```

## Merge a Pull Request

The standing solo-maintainer policy retains PRs and CI without requiring a
second person to approve the Owner's work. It is not an administrator bypass.

1. Confirm the PR targets `main` and contains only the intended scope.
2. Review the diff, its assumptions, failure cases, and validation evidence.
3. Verify checks belong to the current head SHA, not an older commit.
4. Confirm all nine required checks passed; do not merge pending or failed work.
5. Confirm the branch is up to date with `main` and conversations are resolved.
6. Use a normal squash or rebase merge, consistent with linear history.
7. Fetch and fast-forward local `main`; verify the merge result and working tree.
8. Check all nine post-merge results on the resulting main commit. Record the
   commit SHA and run links; a passed PR alone is not post-merge evidence.

Required check names:

| Check | Principal Coverage |
| --- | --- |
| Repository validation | Node policy, placement/docs, tracked generated files, source size, contract map, Rust boundary lint |
| Rust | Fresh RustSec advisory scan, formatting, build, tests, warnings-denied Clippy |
| TypeScript UI | Typecheck, boundary lint, build, API behavior tests |
| Node 24 compatibility | UI, contracts, and license inventory on the second supported Node line |
| Schemas | npm advisory scan including development dependencies, Ajv2020 compilation/fixtures, reviewed dependency licenses |
| Scripts | actionlint, infrastructure regressions, and shell parsing |
| Full deterministic check | Clean-tree aggregate plus artifact/evidence and repository checks |
| Internal candidate artifact reproducibility | Independent internal two-build artifact and evidence checks |
| Memory Placement Gate | Placement rules for repository and memory content |

The aggregate explicitly rejects failed, skipped, cancelled, missing, or unknown
prerequisite results. A skipped job is not adequate evidence of successful work.
Inspect each check result, not just a green-looking overall label.

For CLI-assisted review:

```sh
PR_NUMBER=309  # Example only: set the actual PR number.
gh pr view "$PR_NUMBER" --repo irgordon/ajentic
gh pr diff "$PR_NUMBER" --repo irgordon/ajentic
gh pr checks "$PR_NUMBER" --repo irgordon/ajentic
```

`PR_NUMBER` is a shell variable, not a built-in AJENTIC setting. Once all gates
pass and the Owner authorizes the merge, one linear-history-compatible choice is:

```sh
PR_HEAD_SHA=$(gh pr view "$PR_NUMBER" --repo irgordon/ajentic --json headRefOid --jq .headRefOid)
printf '%s\n' "$PR_HEAD_SHA"
# Only after checking this exact SHA against the reviewed commit and successful CI:
gh pr merge "$PR_NUMBER" --repo irgordon/ajentic --squash --match-head-commit "$PR_HEAD_SHA"
```

Do not add `--admin`
to work around a failing check, and do not force-push a protected branch.

After a confirmed merge, with unrelated local edits preserved:

```sh
git fetch origin
git switch main
git pull --ff-only origin main
git log --oneline -5
git status --short --branch
MAIN_SHA=$(git rev-parse HEAD)
gh api "repos/irgordon/ajentic/commits/$MAIN_SHA/check-runs" \
  --jq '.check_runs[] | [.name, .status, .conclusion, .details_url] | @tsv'
```

Compare the returned check names with the table above. Wait for each required
check on that exact merged commit to conclude successfully. Investigate any
failed, missing, or skipped check before treating the new baseline as validated.

## Verify Protection Without Changing It

```sh
gh api repos/irgordon/ajentic/branches/main/protection
gh api repos/irgordon/ajentic/rulesets
```

Check that strict/up-to-date required statuses are tied to GitHub Actions app
15368, administrator enforcement is enabled, and required approving reviews are
zero. Code-owner/latest-push approval requirements are off; conversations and
linear history are required; force-pushes and deletion of `main` are disabled.

Rulesets are a separate enforcement surface: do not assume a disabled or empty
ruleset means classic protection is absent, or that classic settings describe
every active rule. If a second-person gate reappears, inspect the actual rules
and obtain explicit Owner instruction before changing policy. Do not solve it
by deleting protection. [ADR 002](../architecture/adr-002-solo-maintainer-ci-policy.md)
records the rationale and enforcement limits.

## Handle a Failed Check

Open the failing job, retain its run URL and source SHA, and identify the first
concrete failing step. Reproduce that command locally where possible. Fix the
defect on the PR branch and rerun CI; do not silently weaken a lint or schema
rule to make the status green.

Set `RUN_ID` to the numeric ID of the failed Actions run; use
`gh run view "$RUN_ID" --repo irgordon/ajentic --log-failed` for its logs. A timeout is incomplete validation, not evidence that the product is
incorrect or correct. Distinguish registry outages, runner/toolchain changes,
environmental metadata, and genuine repository defects in the report.

Do not dispatch `rc-publication` or `final-release` to investigate an ordinary
CI failure. Their publication permissions and effects are different.

## Review Dependencies and Toolchain Changes

Check manifest and lockfile together, retained third-party notices, transitive
changes, supported runtimes, and actual clean-runner behavior. Keep `private:
true` on the UI package; an MIT license does not authorize registry publication.

The license gate reviews seven locked development packages against shipped
license files. `fast-uri@3.1.9` now declares BSD-3-Clause and ships a matching
notice; TypeScript uses Apache-2.0. Preserve the notices and update the reviewed
inventory deliberately when the locked selection changes. Do not regenerate
license hashes merely to silence an unexplained failure.

It also verifies the locally bundled Inter/Courier Prime fonts, Lucide icons,
and retained notices against `ui/public/third-party-assets.json`. These assets
have their own OFL/ISC/MIT terms; they do not become MIT-only because the project
is MIT-licensed. The package-oriented SBOM is not a substitute for that asset
inventory. Builds copy reviewed assets without remote font loading.

Required CI includes a RustSec advisory scan of `core/Cargo.lock` in the Rust
job and `npm audit --prefix ui --include=dev --audit-level=low` in the Schemas
job. Scanner download or advisory retrieval failures and reported findings
block the corresponding job. RustSec uses a fresh advisory database and rejects
warnings; npm includes development dependencies. Install-time `--no-audit` is
only a network/performance choice for the deterministic build. Neither a
passing advisory scan nor a license check proves that no vulnerability exists.

Repository structure validation also inspects the actual checkout's Git index.
Local build products and caches can exist without blocking validation when
untracked; committing them fails the structure gate. Run validation from the
repository root, not an extracted archive or a parent repository.

Direct workflow Action references and the Rust, Python and Node versions are
explicitly pinned. Review updates to these pins together and test both supported
Node lines when changing their floors. Hosted Ubuntu 24.04 image revisions and
transitive downloads can still change independently of the repository. Review
new diagnostics and record timing evidence for provisional timeouts.

## Maintain Version History

The active [CHANGELOG.md](../../CHANGELOG.md) uses unique descending
`vMAJOR.MINOR.PATCH` headings with dates. Record only reviewed changes:
increment PATCH for compatible fixes, maintenance, tests, documentation, or
hardening; increment MINOR and reset PATCH for a compatible functional
milestone. A new MAJOR release requires explicit Owner authorization. Do not
use an unnumbered placeholder. The documentation check validates active
version headings, dates, and ordering; review still establishes the accuracy
and appropriate increment of each entry.

Read the latest numbered entry in `CHANGELOG.md` for the source version, and
check [GitHub Releases](https://github.com/irgordon/ajentic/releases) for the
actually published snapshot. Cargo and npm package metadata remain 0.1.0.
These identify different things. PR merges and changelog increments do not
publish packages, create tags, or update the published snapshot. For older records, preserve
original phase/evidence references and the archived history. See
[governance](../governance/GOVERNANCE.md#26-changelog-rule).

## Preserve Release Evidence

The existing final v1.0.0 release is already published. Its tag targets
`6734a5b3cc223c41288b14575ad40f6fcf23fb6f`; `v1.0.0-rc.1` remains its source RC.
Use read-only evidence checks, not a redispatch:

```sh
git ls-remote --tags origin
gh api repos/irgordon/ajentic/releases/tags/v1.0.0
gh api repos/irgordon/ajentic/actions/runs/27307966684
```

Preserve the [final workflow](https://github.com/irgordon/ajentic/actions/runs/27307966684),
[release](https://github.com/irgordon/ajentic/releases/tag/v1.0.0),
[attestation](https://github.com/irgordon/ajentic/attestations/30684159), and
[closure record](../operations/post-v1-release-closure-phase-195.md).
For annotated tags, distinguish a tag object from its peeled commit target.

The existing final-release workflow is bounded to v1.0.0 and the original RC;
it is not a generic v1.0.1 publisher. The RC workflow is likewise bounded. Do not
reuse their confirmation values as permission for a new release, manually move
tags, or recreate an existing release. A future release needs an explicitly
authorized scope, reviewed version strategy, correctly bounded workflow, and
separately verified evidence. This handbook grants none of that authorization.

The changelog version, release tag, and `core`/`ui` package versions are separate identity surfaces;
the package manifests currently retain 0.1.0. Do not silently normalize them
to match a tag. Record any authorized version strategy before making a change.

## Keep the Documentation Honest

Maintain one audience-oriented entry point in this wiki and keep the root README
compact. Recheck exact labels and expected outcomes when the interface changes.
Explain technical terms for users; keep implementation detail in developer and
maintainer references. Record actual commands, skipped/unrun checks, and limits.

The basic simulation is supported as a local example. The combined provider
exercise currently rejects its materialization step with
`provider_execution_result_id_mismatch`; keep this visible until a scoped fix
is implemented and verified. Other reviewed outcome/claim authority gaps are
not closed merely because CI passes. See [capabilities and limits](capabilities-and-limits.md).

Follow the active checklist and changelog boundaries. Do not make historical
phase documents into a parallel task tracker or invent new governance-only work
in place of fixing functional problems.
