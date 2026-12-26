---
truth_dimension: orientation
authority_level: advisory
mutation_path: readme_update
---

# Getting Started

[Documentation home](README.md) | [User guide](user-guide.md) | [Get help](troubleshooting.md)

**Audience:** operators, reviewers, researchers, and anyone evaluating the
local example. No coding or provider credentials are needed once it is running.
If the page does not open, the person setting it up should use [Installation](installation.md).

## What AJENTIC Is For

Imagine reviewing a report written with AI. Even when the report reads well,
it may miss an important fact or fail to meet the original instructions.
AJENTIC is designed to help you review the work by bringing the draft, the
recorded checks, and your review choice together. Ask:

- What was produced?
- What was actually checked?
- What is missing or uncertain?
- What decision did I record?

Today's local example lets you practice that process with a built-in sample.
It does not accept your own documents or connect to a live AI chat service.
You can review the sample without coding or signing in, and your notes and
choices stay in the current page until you reset or refresh it.

## What You Need Today

If someone has started AJENTIC on your computer, open
[http://127.0.0.1:5173](http://127.0.0.1:5173). This local address refers to your
computer, not a public AJENTIC website. Otherwise, follow [Installation](installation.md),
or ask a developer to set it up with you. No packaged installer or hosted sign-in
is provided by this setup.

You do not need an AI-service account, payment details, or a secret API key to
try the sample. Do not paste credentials into the example or a support report.

## Your First Review

Allow about ten minutes once the page is running. No coding is needed.

### 1. Recognize the example

Look for **AJENTIC**, **Local Demo**, and **File Changes**. The screen starts on
**Compare**, with sample Before/After text. **Sample Comparison** and **No Files
Written** identify it as an illustration, not generated file output.

"Demo" means predictable, pre-made data is used instead of a real AI service.
You can inspect this comparison before running anything.

### 2. Load the sample draft

Click **Run Sample** in the top bar. On a small screen it uses a play icon with
the same accessible name. This loads a draft and recorded display checks; it
does not execute a live tool.

Select **Result**. Under **Draft Output**, you should see **Deterministic local
stub candidate**. That technical name means the same built-in example is used
each time, not a new AI answer. The file comparison is a separate illustration,
not a file created from this draft.

### 3. Read the checks

Open **Check Details** in Result. The reason says **deterministic fixture
satisfies local shell display checks only**. In everyday language: the example
passed checks for this local display exercise. That does not prove its facts
are correct or a real task is finished.

For the sample, **Run Status** is `stub_completed`; **Policy** and
**Validation** both show `pass_for_local_stub_review`. **Output Trust** is
`false`. These exact words describe the local display check, not independently
verified output. **View / Checks**, or the evidence counts beside Tool Result,
opens other evidence, including blocked, missing, rejected, or unknown items.

### 4. Record a choice

Under **Review Decision**, select **Record Approval** or **Reject Draft**.
These buttons record a local choice only. They do not send messages, execute
tools, publish work, write files, or approve releases.

The footer confirms **Approval recorded for this local sample.** or **Rejection
recorded for this local sample.** Both decision buttons then become disabled.

Select **Activity**, then expand **Decision History**. **Decision Count** becomes
`1`; the record shows `approve` or `reject` and its identifier. Return to Result /
Check Details: **Run Status** is now `intent_recorded` and **Output Trust**
remains `false`. This is a review record, not proof that external work was
completed.

### 5. Practice the other choice

Only one review decision is accepted for this sample in the session. Choose
**View / Reset Example** or refresh, run the sample again, and select the other
choice. Resetting clears the example and notes. **Do not rely on this page as
saved work.**

## What You Accomplished

You loaded a draft, inspected what its checks covered, recorded a review choice,
and found that choice in the history. This demonstrates why AJENTIC separates
a draft, a check result, and a person's review.

You did not connect a live AI service, independently verify a fact, or complete
a real-world task. Those different claims need their own support.

## Where to Go Next

- [User guide](user-guide.md): tabs, comparison, notes, statuses, and optional tests.
- [Glossary](glossary.md): technical words in everyday language.
- [Troubleshooting](troubleshooting.md): disabled controls, rejected requests, or setup problems.
- [Capabilities and limits](capabilities-and-limits.md): examples versus live capabilities.
