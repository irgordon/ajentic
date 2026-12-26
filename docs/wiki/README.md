---
truth_dimension: orientation
authority_level: advisory
mutation_path: readme_update
---

# AJENTIC Documentation

AJENTIC helps make AI-assisted work easier to inspect: look at the proposed
answer, see the recorded checks, and keep the review separate from a confident
claim that the work is finished. People remain responsible for what they trust.

**Start here:** the current browser experience is a local demonstration using
pre-made examples. You can practice reviewing a sample and recording a decision.
It is not a general-purpose AI chat app or a live connection to an AI service.

## Choose Your Guide

| Audience | Start Here | What You Will Be Able to Do |
| --- | --- | --- |
| Operator / reviewer (no coding required) | [Getting started](getting-started.md), then [User guide](user-guide.md) | Compare the sample file, inspect draft checks, record one review decision, find the record, and reset the example. |
| Local installer / technical support | [Installation](installation.md), then [Troubleshooting](troubleshooting.md) | Download the source, select supported runtimes, start the loopback-only browser server, and help an operator recover from errors. |
| Developer / contributor | [Developer guide](developer-guide.md) | Locate exact field names and control handlers, develop a scoped change, and verify it without expanding runtime authority. |
| Repository maintainer / release steward | [Maintainer guide](maintainer-guide.md) | Review a PR, interpret CI evidence, maintain version history, and verify the existing release without republishing it. |
| Anyone reading unfamiliar terms | [Plain-language glossary](glossary.md) | Understand technical terms and [status values](user-guide.md#read-statuses-without-guessing). |

An operator reviews the example; a person who installs it starts and stops the
local server. Neither role needs a provider key. Developer Details is optional
test evidence, not a configuration wizard for a real AI service. A maintainer
handles repository changes, not the operator's review decisions.

## All Guides

- [Getting started: your first sample review](getting-started.md)
- [User guide: understand the screen and your decisions](user-guide.md)
- [Installation: get the local interface running](installation.md)
- [Developer guide: understand, change, and test the project](developer-guide.md)
- [Maintainer guide: keep the repository healthy](maintainer-guide.md)
- [Troubleshooting: what to do when something does not work](troubleshooting.md)
- [Glossary: technical words in everyday language](glossary.md)
- [Capabilities and limits: what exists today](capabilities-and-limits.md)

These guides describe the source checkout containing them. The numbered
[change history](../../CHANGELOG.md) records later repository changes; the
published [v1.0.0 release](https://github.com/irgordon/ajentic/releases/tag/v1.0.0)
is a separate snapshot. The private npm package and Rust crate still report
0.1.0. Do not infer a new download, installable package, or supported capability
from a changelog number. The [project README](../../README.md) remains the
short product overview.

This wiki explains the project. It does not replace its
[governance rules](../governance/GOVERNANCE.md), change the software's permissions,
or authorize a release.
