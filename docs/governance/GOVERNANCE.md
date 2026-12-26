---
truth_dimension: normative
authority_level: authoritative
mutation_path: governance_pr
---
# GOVERNANCE.md
This document defines the normative truth of AJENTIC.

It defines what must always be true for the project, repository, and harness authority model.

It does not define implementation status, roadmap progress, release history, operational procedures, UI layout, or example usage.
## 1. System identity

AJENTIC is a deterministic control layer for model-driven work.

AJENTIC is not an autonomous agent.

AJENTIC is not a general chat application.

AJENTIC is not a UI-authoritative system.

AJENTIC is not a Bash-governed runtime.

AJENTIC exists to constrain, observe, validate, record, replay, and audit work performed with local or cloud large language models.

## 2. Authority model
Rust is the only authoritative runtime surface.
The Rust core owns runtime authority for:
- state
- policy
- validation
- context assembly
- memory access
- execution
- ledger recording
- replay
- audit projection generation
- API boundaries
- CLI boundaries
No TypeScript, Bash, workflow, documentation, memory entry, example, or model output may create runtime authority.
## 3. Model-output rule
Model output is untrusted input.
Model output may propose:
- actions
- text
- code
- plans
- explanations
- candidate artifacts
- review comments
Model output must not directly mutate:
- authoritative state
- memory
- policy
- ledger
- replay inputs
- execution results
- schemas
- tests
- repository files
Model output becomes reviewable candidate material only after applicable validation.
Model output does not become evidence merely because it passed a candidate boundary.
Any authoritative decision or verified factual claim must be derived from independently recorded evidence through Rust-owned authority paths.
## 4. Intent rule
External surfaces submit typed intents only.
An intent is a request.
An intent is not authority.
The UI, CLI, scripts, workflows, model adapters, and operator surfaces may submit requests only through typed boundaries.
Rust decides whether an intent is valid.
Rejected intents must not mutate authoritative state.
Accepted intents must produce auditable events where required.
## 5. Required mutation path
All mutation requests must follow the authoritative path:

```text
request or model output
  → typed intent or typed input
  → Rust API or CLI
  → policy
  → state
  → validation
  → execution or memory operation
  → ledger
  → replay
  → audit projection
  → UI/API display
```

No surface may bypass this path.

## 6. Rust rule

Rust owns the harness authority boundary.

Rust must:

* validate typed input at authoritative boundaries
* enforce policy and state constraints
* accept or reject intents
* control memory access through typed paths
* control execution paths
* record accepted authoritative events
* support deterministic replay
* produce audit projections
* expose API and CLI surfaces without bypassing policy, state, validation, memory, ledger, or replay

Rust must reject malformed, incomplete, unauthorized, unverifiable, or schema-invalid payloads.

## 7. UI rule

The TypeScript UI is a review and operator-intent surface.

The UI may:

* display state projections
* display context projections
* display memory projections
* display policy and validation results
* display run timelines
* display replay reports
* display audit projections
* submit typed operator intents

The UI must not:

* directly mutate authoritative state
* directly mutate memory
* write ledger events
* decide policy outcomes
* decide validation outcomes
* repair replay failures
* call model providers directly
* infer authority from displayed data

Validated UI data is renderable data, not authoritative state.

## 8. Browser UI rule

The browser UI exists for human operators who need to inspect and guide harness runs without living in the terminal.

The browser UI must keep core harness functions visible and understandable.

The browser UI must prefer readable cards, tables, timelines, diagrams, controls, and status indicators over raw structured text.

Raw JSON may be available for diagnostics, but raw JSON must not be the default human review surface.

The browser UI must remain responsive across desktop, tablet, and mobile views.

The browser UI may later be packaged as a desktop application, but packaging must not change runtime authority.

A desktop shell must remain a transport and display surface.

Primary UI copy must use plain language and keep raw technical status available in diagnostics or detail views. Blocked, failed, unknown, malformed, missing, and rejected outcomes must remain visible. Changes must not introduce UI-owned release, promotion, production, signing, deployment, publishing, or credential-changing authority. External font loading and heavy UI dependencies require explicit scope.

## 9. Bash rule

Bash scripts are operator glue.

Scripts may:

* call Rust CLI commands
* start local support processes
* run local checks
* invoke replay through Rust
* request memory snapshots through Rust
* clear ephemeral memory through Rust
* start the UI

Scripts must not:

* implement policy
* directly edit authoritative state
* write ledger entries
* mutate persistent memory directly
* bypass Rust validation
* create independent runtime decisions

Scripts must be replaceable by direct Rust CLI invocation without changing behavior.

## 10. Workflow rule

GitHub workflows are enforcement surfaces.

Workflows may:

* run deterministic checks
* validate schemas
* run tests
* detect artifact placement violations
* validate memory placement
* validate frontmatter
* attach advisory agent review evidence

Workflows must not:

* create standalone governance
* introduce rules absent from governance, architecture, schemas, tests, or code
* treat model or agent judgment as authoritative
* mutate runtime state
* rewrite truth dimensions outside normal review

If a workflow enforces a rule, the rule must be traceable to an authoritative source.

### Solo-maintainer merge policy

Changes to `main` must use pull requests with passing required GitHub Actions
checks on an up-to-date branch. These requirements apply to administrators too.
The required checks are Full deterministic check, TypeScript UI, Node 24
compatibility, Schemas, Scripts, Rust, Repository validation, Internal candidate
artifact reproducibility, and Memory Placement Gate.

While the project has a solo maintainer, the required approving-review count is
zero. Code-owner approval and approval of the latest push must not introduce a
second-person approval gate. Optional reviews remain welcome; unresolved review
conversations must be resolved before merge.

Use squash or rebase merging to preserve linear history. Force-pushes and branch
deletion on `main` remain prohibited. Do not disable protection or bypass CI to
avoid a review deadlock. Only explicit Owner instruction may change this policy.
Passing CI permits the repository merge path; it grants no runtime or release
authority.

### Release and distribution boundaries

Release execution requires explicit Owner authorization and scope for the specific operation in the active phase. Tags, GitHub Releases, public artifact or package publication, installers, update channels, deployments, signing, and notarization must not be introduced or executed outside that scope.

Use the explicitly authorized release workflow and verify the intended tag, target commit, and required preconditions before publication. Do not force-push release tags or push all tags as a shortcut. Validation, reproducibility, checksums, SBOMs, provenance, attestations, package metadata, and license presence are evidence or identity information, not approval for release, distribution, or production readiness. Internal candidate artifacts must remain internal unless a separately authorized release path accepts them.

Keep workflow permissions least-privilege: validation uses read-only permissions; `contents: write` is limited to explicitly authorized publication jobs; `id-token: write` and `attestations: write` are limited to explicitly authorized attestation jobs. Private signing keys require explicit Owner authorization. Preserve branch protection and do not bypass release or CI gates.

The selected project license is MIT, as recorded in `LICENSE`. License changes or dual licensing require explicit Owner authorization. Third-party code and assets require a compatible license and recorded notices or review evidence.

## 11. Contract rule

Contract truth lives in schemas/.

JSON Schema defines shared data contracts.

TypeScript types and runtime validators must be generated from JSON Schema where feasible.

Generated TypeScript types are compile-time derivatives.

Generated runtime validators are boundary-checking derivatives.

Hand-written TypeScript interfaces or Zod schemas must not redefine contract truth.

Rust structs must not redefine shared contract truth in conflict with schemas.

Any contract change requires the schema_change mutation path and required version handling.

## 12. TypeScript binding rule

TypeScript bindings are non-authoritative derivatives of schema contracts.

Generated TypeScript files must not be hand-edited.

Generated validators must not weaken schema constraints.

Hand-written adapters may exist only as temporary non-authoritative wrappers.

UI components must receive already-validated typed data where feasible.

UI components must not perform contract validation internally as a substitute for boundary validation.

## 13. Memory rule

Memory is governed data.

Memory is not documentation.

Memory is not policy.

Memory must not contain:

* normative rules
* roadmap commitments
* changelog entries
* architecture authority
* procedural checklists
* schema definitions

Persistent memory must be typed, versioned, and provenance-bearing.

Ephemeral memory must be run-scoped and must not be committed.

Memory content may be used only after validation through Rust-owned paths.

## 14. Context rule

Context is the bounded set of material made visible to a model.

The harness must prefer minimal, relevant, auditable context slices over maximal context accumulation.

Context packets must be inspectable.

Context slices must carry provenance where required.

Context does not create authority by itself.

Model-visible context must not silently bypass governance, architecture, memory, schema, or validation boundaries.

## 15. Provider rule

Model providers are adapters.

Providers may be local or cloud-based.

Provider output is untrusted.

Provider adapters must not own policy.

Provider adapters must not own state.

Provider adapters must not write ledger entries directly.

Provider adapters must not mutate memory directly.

Provider responses must return through Rust validation before use.

Integration with local large language models, Codex Desktop, Antigravity, or similar model environments must not reduce Rust-owned authority.

## 16. Ledger rule

The ledger records accepted authoritative events.

Ledger append is authoritative.

Ledger read is observational.

The ledger does not decide validity.

The ledger must not repair, reinterpret, reorder, or silently discard accepted events.

Accepted state transitions must be represented by typed ledger events where required.

No UI, Bash script, workflow, provider adapter, documentation file, memory entry, or model output may write ledger events directly.

## 17. Replay rule

Replay reconstructs runs from ledger entries and recorded inputs.

Replay must be deterministic.

Replay must fail closed on missing, malformed, reordered, conflicting, or unverifiable inputs.

Replay must not repair ledger history.

Replay must not infer missing authority.

Replay must not reinterpret invalid event ordering as valid.

## 18. Audit rule

Audit surfaces are projections.

Audit may render, summarize, export, or explain ledger and replay outputs.

Audit must not create authority.

Audit must not mutate:

* state
* memory
* policy
* ledger
* replay
* execution results

Audit output may be displayed by the UI or exported for human review.

## 19. Reviewable candidate and verified outcome rule

Raw model output is not a reviewable candidate.

A reviewable candidate has passed the bounded validation, policy, replay, and receipt checks applicable to candidate review.

A reviewable candidate is not task completion, verified truth, or proof of an external effect.

A verified outcome additionally requires, where applicable:

* originating task or intent
* bounded context provenance
* bound validation and policy receipts
* action-outcome records
* independently observed required postconditions
* claim-level evidence status
* hash-chained ledger events
* replay re-derivation
* audit projection

The UI must visually distinguish raw model output, reviewable candidate material, and verified outcomes.

## 20. Truth-dimension rule

Each artifact type has one truth dimension.

Artifact	Truth dimension	Meaning
GOVERNANCE.md	Normative truth	What must always be true.
ARCHITECTURE.md	Structural truth	How the system is organized.
docs/roadmap/	Planned truth	What may be attempted next.
CHANGELOG.md	Historical truth	What has already changed.
checklists/	Procedural truth	Steps for bounded execution events.
core/ and tests/	Executable truth	What the system actually does.
schemas/	Contract truth	What shared data must satisfy.
memory/	Data truth	Governed facts and run-scoped memory.
README.md	Orientation truth	Human overview.
AGENTS.md	Navigation truth	Agent entrypoint and source index.
docs/examples/	Illustrative truth	Non-authoritative examples.

Truth dimensions must not collapse into each other.

A document that mixes truth dimensions must be split before it becomes authoritative.

## 21. Artifact placement rule

Artifacts must live in the directory that matches their declared truth dimension.

Governance belongs in:

GOVERNANCE.md
docs/governance/

Architecture belongs in:

ARCHITECTURE.md
docs/architecture/

Roadmap planning belongs in:

docs/roadmap/

Historical change records belong in:

CHANGELOG.md

Procedural checklists belong in:

checklists/

Contract schemas belong in:

schemas/

Governed memory belongs in:

memory/

Examples belong in:

docs/examples/

README must remain orientation only.

AGENTS.md must remain navigation only.

## 22. Mutation-path rule

Each artifact type must use the correct mutation path.

Artifact type	Mutation path
Governance	governance_pr
Architecture	architecture_pr
Roadmap	roadmap_update
Changelog	changelog_entry
Checklists	checklist_revision
Code and tests	code_change
Schemas	schema_change
Memory	memory_update
Examples	example_update
README	readme_update
AGENTS.md	agents_update

Changing an artifact through the wrong mutation path is a governance violation.

## 23. Phase execution rule

Phases must execute through one active checklist.

The active checklist is:

checklists/current-phase.md

The durable phase plan lives in:

docs/roadmap/phase-map.md

Completed accepted work is recorded in:

CHANGELOG.md

Agents must work one task surface at a time.

Agents must not create additional phase task files unless explicitly requested through the roadmap or governance mutation path.

Agents must not record phase completion in the roadmap.

Agents must not place historical claims in checklists.

## 24. AGENTS.md rule

AGENTS.md is a navigation contract.

It is not the system of record.

It must remain short, stable, and non-authoritative.

It must point to authoritative sources rather than restating them.

The navigation contract must exist at the repository root. Limit it to 60 physical lines and 500 whitespace-delimited words, including frontmatter. Its nonblank body lines must consist of the `# AGENTS.md` title, the declaration `This file is non-authoritative. Follow the applicable sources below.`, the `## Sources` heading, and a single `Source | Purpose` Markdown table. Each row must contain one backtick-delimited repository-relative path and a short descriptive purpose of no more than 20 whitespace-delimited words. Paths must resolve to existing repository-local files or directories and must not be duplicated. Directories use a trailing slash. Phase-specific references and release version instructions belong in their scoped sources, not in this index.

The navigation table must identify at least `docs/governance/GOVERNANCE.md`, `docs/governance/phase-execution-contract.md`, `docs/architecture/ARCHITECTURE.md`, `docs/roadmap/phase-map.md`, `checklists/current-phase.md`, `CHANGELOG.md`, `schemas/`, and `.github/instructions/`. Documentation validation checks the bounded form and required destinations; human review remains responsible for semantic correctness.

AGENTS.md must not contain:

* full governance
* architecture definitions
* roadmap content
* changelog entries
* examples
* implementation history
* operational checklists
* provider-specific instructions
* long prompt libraries

## 25. README rule

README.md is human orientation.

README.md is non-authoritative.

README.md may explain:

* project purpose
* project status
* intended users
* repository model
* high-level concept
* human-readable overview

README.md must not define:

* runtime authority
* governance rules
* architecture authority
* roadmap commitments
* executable behavior
* schema contracts

## 26. Changelog rule

CHANGELOG.md records historical truth.

CHANGELOG.md may contain completed accepted work only.

CHANGELOG.md must not contain:

* future plans
* proposed phases
* speculative capability
* roadmap commitments
* procedural instructions
* claims of runtime capability that does not exist

Active changelog entries use unique, strictly descending three-part version
headings (`vMAJOR.MINOR.PATCH - YYYY-MM-DD`) and record accepted work only.
Do not use an "Unreleased" heading or any equivalent unnumbered placeholder.
Increment PATCH for maintenance, documentation, fixes, and compatible hardening;
increment MINOR and reset PATCH for a compatible functional milestone.
The initial pre-v1 phase history uses `v0.<phase>.<patch>` in the active log;
archived historical records retain their original phase markers. MAJOR changes
require an explicitly authorized new release identity.

A changelog version identifies repository change history. It does not create
a Git tag, publish a GitHub Release, change package metadata, or grant release
or runtime authority. Preserve the recorded phase identifiers and acceptance
evidence when normalizing old labels.

## 27. Roadmap rule

Roadmap documents describe planned truth.

Roadmap documents may contain:

* planned phases
* sequencing
* dependencies
* intended scope
* validation gates
* exit criteria
* production-readiness targets

Roadmap documents must not contain:

* completed-work claims
* changelog entries
* immutable governance rules
* permanent architecture authority
* bounded procedural checklists

## 28. Checklist rule

Checklists define procedural truth.

Checklists guide bounded execution events.

Checklists may contain:

* active phase tasks
* release steps
* audit steps
* migration steps
* validation steps
* deferred items
* validation logs

Checklists must not define:

* timeless rules
* permanent authority boundaries
* architecture definitions
* roadmap phases
* changelog entries

## 29. Example rule

Examples are illustrative only.

Examples may show:

* sample prompts
* sample workflows
* sample inputs
* sample outputs

Examples must not define:

* policy
* required behavior
* acceptance criteria
* hidden tests
* architecture rules
* governance rules

If an example describes required behavior, that behavior must move to governance, architecture, schemas, tests, or code.

## 30. Testing rule

Tests and code define executable truth.

Tests must cover deterministic behavior where behavior exists.

Tests must include negative paths where authority boundaries are involved.

Tests must avoid interpretive ambiguity.

A feature should not be treated as implemented merely because it is described in documentation.

When documentation and executable behavior conflict, the conflict must be resolved by changing one or both surfaces so the repository returns to a coherent authority model.

## 31. Validation rule

Validation must be deterministic where it creates authority.

Validation must not accept missing evidence.

Validation must not accept malformed evidence.

Validation must not treat heuristic confidence as pass.

Validation must not treat model agreement as pass.

Validation must distinguish advisory evidence from authoritative decisions.

## 32. Failure rule

Unknown is not pass.

Missing evidence is not pass.

Malformed evidence is not pass.

Heuristic confidence is not pass.

Model agreement is not pass.

Provider output is not pass.

UI display state is not pass.

Authority requires deterministic acceptance through Rust-owned paths.

## 33. Negative patterns

The repository must not develop any of the following patterns:

* monolithic AGENTS.md
* governance hidden in README
* architecture hidden in roadmap
* future plans in changelog
* completed work in roadmap
* schemas outside schemas/
* memory as documentation
* memory as policy
* UI authority leakage
* Bash authority leakage
* workflow-only governance
* examples as implicit rules
* model output as accepted work
* replay repair
* audit authority
* hand-written TypeScript or Zod contract truth
* provider-owned policy
* provider-owned state
* terminal-only review as the production UI model

## 34. Non-goals

AJENTIC is not:

* an autonomous agent
* a general chat application
* a UI-authoritative system
* a Bash-governed runtime
* a workflow-governed runtime
* a memory-driven policy engine
* an examples-as-contracts system
* a maximal-context assembly system
* a provider-trusting infrastructure
* a prose-hidden governance system
* a raw JSON dashboard as the primary human interface

## 35. Conflict resolution

If two artifacts claim the same authority, the artifact with the correct truth dimension and placement controls.

If both artifacts are correctly placed but conflict, the top-level anchor controls:

* GOVERNANCE.md controls normative conflicts.
* ARCHITECTURE.md controls structural conflicts.
* schemas/ controls contract conflicts.
* core/ and tests/ control executable behavior.

The conflicting artifact must be corrected through its declared mutation path.

## 36. Drift rule

Documentation drift is governance debt.

Behavior drift is architecture risk.

Truth-dimension collapse is an audit failure.

Authority leakage is a system failure.

A document, workflow, script, UI surface, memory entry, or model output that violates these rules must be corrected before it becomes authoritative or operationally relied upon.

## 37. Completion-integrity invariants

The following invariants are permanent:

1. No self-attestation. A model, adapter, tool, or caller cannot validate its own claims.
2. A verdict is not evidence. Passing status must be derived from recorded evidence.
3. Completion requires independently observed postconditions.
4. Every material claim is supported, contradicted, or explicitly unverified.
5. Partial success is not success.
6. Material errors and side effects cannot be omitted from the authoritative result.
7. Approval is exact-action-bound, one-time, and expiring where appropriate.
8. Untrusted content cannot become instruction without explicit authority delegation.
9. Model-generated memory cannot activate itself.
10. Replay re-derives decisions from recorded facts and bound receipts.
11. Model agreement and evaluator consensus are advisory, not proof.
12. Unknown or unresolved state returns control to a human.
13. A changed objective requires a new typed intent and task contract.
14. A retry cannot assume the preceding attempt had no side effects.
15. Simulation output cannot share verified production-outcome classifications.
