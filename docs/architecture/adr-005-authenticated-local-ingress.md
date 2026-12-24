---
truth_dimension: structural
authority_level: authoritative
mutation_path: architecture_pr
---

# ADR 005 - Authenticated local identity ingress

Rust accepts typed requests over a protected Linux x86-64 Unix-domain
SOCK_SEQPACKET endpoint. The dedicated service owns the sole authoritative
registry for that endpoint. Kernel-supplied message credentials and
connection credentials must match. Caller-supplied identity and role fields
are not authorization inputs. A host UID maps to one principal and role
through root-administered enrollment. Identity administration is separate
from Operator and Observer. A UID identifies an OS account, not a human or
independent controlling organization.

The service opens enrollment through trusted directory descriptors and
constrained kernel path resolution, checks owner, mode, file type and size
on the opened handle, and rejects ambiguous entries. It uses the pinned
Linux-target rustix dependency with std, fs, net, process and rand features.
The private platform module owns OS operations. The authority module owns
session and receipt semantics. No token, receipt mint or mutable authority
object crosses the IPC boundary. The initial request is authentication
only, with a bounded connection-scoped session and display-only response.

Distinct privileged accounts, a dedicated non-root service UID, protected
root-managed ancestors and no hostile same-UID or root processes are
assumptions of this local reference mechanism. Unenrolled workers and
delegated sockets from other UIDs must be rejected. No fallback on unsupported
platforms. This decision does not activate factual verification, durable
approvals, providers, browser integration, or deployment.
