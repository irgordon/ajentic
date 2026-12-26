---
truth_dimension: orientation
authority_level: advisory
mutation_path: readme_update
---

# AJENTIC Documentation

AI can help you write, solve problems, or prepare work faster. It can also
make mistakes, leave out important information, or sound certain when it is
wrong. AJENTIC is designed to help you review AI-assisted work before you
rely on it.

Imagine an AI drafts a report. You want to see what changed, whether the
required checks were performed, and what still needs your attention. AJENTIC
brings those pieces together so you can make an informed review decision.

**What you can try today:** the local browser app uses a built-in sample, not
a live AI service. Open the sample, compare the example text, inspect its
recorded checks, and try recording your own approval or rejection. You do not
need an AI account or secret key. Your choices and notes last only until you
refresh or reset the example.

[Start your first review](getting-started.md) if the app is already running.
If it is not, use [Installation](installation.md) or ask someone to help set
it up on your computer.

## Choose Your Guide

| Audience | Start Here | What You Will Be Able to Do |
| --- | --- | --- |
| User / reviewer (no coding required) | [Getting started](getting-started.md), then [User guide](user-guide.md) | Compare the sample file, inspect draft checks, record one review decision, find the record, and reset the example. |
| Installer / technical support | [Installation](installation.md), then [Troubleshooting](troubleshooting.md) | Download the source, select supported runtimes, start the loopback-only browser server, and help an operator recover from errors. |
| Developer / contributor | [Developer guide](developer-guide.md) | Locate exact field names and control handlers, develop a scoped change, and verify it without expanding runtime authority. |
| Maintainer / release steward | [Maintainer guide](maintainer-guide.md) | Review a PR, interpret CI evidence, maintain version history, and verify the existing release without republishing it. |
| Anyone reading unfamiliar terms | [Plain-language glossary](glossary.md) | Understand technical terms and [status values](user-guide.md#read-statuses-without-guessing). |

The first review needs no programming. The installation guide is for the
person starting the app. Developer Details in the browser is for optional
local tests, not for setting up a real AI service. Developers change the
software; maintainers review changes and manage releases.

## All Guides

- [Getting started: your first sample review](getting-started.md)
- [User guide: understand the screen and your decisions](user-guide.md)
- [Installation: get the local interface running](installation.md)
- [Developer guide: understand, change, and test the project](developer-guide.md)
- [Maintainer guide: keep the repository healthy](maintainer-guide.md)
- [Troubleshooting: what to do when something does not work](troubleshooting.md)
- [Glossary: technical words in everyday language](glossary.md)
- [Capabilities and limits: what exists today](capabilities-and-limits.md)

These guides describe the source checkout containing them. For a published
download, visit [GitHub Releases](https://github.com/irgordon/ajentic/releases)
and follow the documentation included with that version. The
[numbered change history](../../CHANGELOG.md) records accepted source changes;
its newest entry is not automatically a published release. Package versions
are tracked separately. See [Capabilities and limits](capabilities-and-limits.md)
for what the current app supports.

This wiki explains the project. It does not replace its
[governance rules](../governance/GOVERNANCE.md), change the software's permissions,
or authorize a release.
