//! Authenticated identity and opaque, registry-backed receipt primitive.
//! Linux ingress is the only production authentication path.
use crate::integrity::Digest;
use std::collections::HashMap;

mod platform;

pub const SESSION_CREDENTIAL_BYTES: usize = 32;
pub const SESSION_ID_BYTES: usize = 16;
pub const AUTHORITY_ID_BYTES: usize = 16;
const SESSION_ID_ATTEMPTS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Operator,
    Observer,
    /// Identity administration (revocation) only. Grants no harness
    /// action authority and no receipt domain: administering identities
    /// is a separate privilege from operating the system.
    IdentityAdmin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReceiptDomain {
    OutcomeVerification,
    Authorization,
    MemoryVerification,
    ContextClassification,
}

impl ReceiptDomain {
    /// The only session role permitted to issue in this domain.
    /// Context classification returns `None`: it is a Rust classification
    /// boundary, not something any session may issue a receipt for.
    fn required_role(self) -> Option<Role> {
        match self {
            ReceiptDomain::OutcomeVerification => Some(Role::Observer),
            ReceiptDomain::Authorization => Some(Role::Operator),
            ReceiptDomain::MemoryVerification => Some(Role::Observer),
            ReceiptDomain::ContextClassification => None,
        }
    }
    fn tag(self) -> &'static str {
        match self {
            ReceiptDomain::OutcomeVerification => "ajentic:receipt:outcome:v2",
            ReceiptDomain::Authorization => "ajentic:receipt:authorization:v2",
            ReceiptDomain::MemoryVerification => "ajentic:receipt:memory:v2",
            ReceiptDomain::ContextClassification => "ajentic:receipt:context:v2",
        }
    }
}

/// Exact facts a receipt is bound to. Constructed only through
/// `ReceiptBinding::new`, which rejects empty identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReceiptBinding {
    run_id: String,
    task_contract_digest: Digest,
    action_id: String,
    evidence_digest: Digest,
}

impl ReceiptBinding {
    pub fn new(
        run_id: impl Into<String>,
        task_contract_digest: Digest,
        action_id: impl Into<String>,
        evidence_digest: Digest,
    ) -> Result<Self, IdentityError> {
        let run_id = run_id.into();
        let action_id = action_id.into();
        if run_id.trim().is_empty() || action_id.trim().is_empty() {
            return Err(IdentityError::InvalidBinding);
        }
        Ok(ReceiptBinding {
            run_id,
            task_contract_digest,
            action_id,
            evidence_digest,
        })
    }
    pub fn run_id(&self) -> &str {
        &self.run_id
    }
    pub fn action_id(&self) -> &str {
        &self.action_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityError {
    EntropyUnavailable,
    IngressUnavailable,
    InvalidIngressRequest,
    UntrustedEnrollmentSource,
    UnknownCredential,
    InvalidEnrollment,
    InvalidBinding,
    InvalidLifetime,
    PrincipalExpired,
    PrincipalRevoked,
    SessionExpired,
    SessionRevoked,
    RoleMismatch { required: Role, presented: Role },
    RoleNotAuthorized { role: Role },
    IdentityBindingMismatch,
    AuthorityMismatch,
    CapacityExceeded,
    SerialExhausted,
    SessionCollision,
    UnknownReceipt,
    ReceiptBindingMismatch,
    ReceiptDomainMismatch,
    DomainNotIssuableBySession,
    ReceiptIssuerNotLive,
    ReceiptExpired,
}

impl IdentityError {
    pub fn code(&self) -> &'static str {
        match self {
            IdentityError::EntropyUnavailable => "identity.entropy_unavailable",
            IdentityError::IngressUnavailable => "identity.ingress_unavailable",
            IdentityError::InvalidIngressRequest => "identity.invalid_ingress_request",
            IdentityError::UntrustedEnrollmentSource => "identity.untrusted_enrollment_source",
            IdentityError::UnknownCredential => "identity.unknown_credential",
            IdentityError::InvalidEnrollment => "identity.invalid_enrollment",
            IdentityError::InvalidBinding => "identity.invalid_binding",
            IdentityError::InvalidLifetime => "identity.invalid_lifetime",
            IdentityError::PrincipalExpired => "identity.principal_expired",
            IdentityError::PrincipalRevoked => "identity.principal_revoked",
            IdentityError::SessionExpired => "identity.session_expired",
            IdentityError::SessionRevoked => "identity.session_revoked",
            IdentityError::RoleMismatch { .. } => "identity.role_mismatch",
            IdentityError::RoleNotAuthorized { .. } => "identity.role_not_authorized",
            IdentityError::IdentityBindingMismatch => "identity.binding_mismatch",
            IdentityError::AuthorityMismatch => "identity.authority_mismatch",
            IdentityError::CapacityExceeded => "identity.capacity_exceeded",
            IdentityError::SerialExhausted => "identity.serial_exhausted",
            IdentityError::SessionCollision => "identity.session_collision",
            IdentityError::UnknownReceipt => "identity.unknown_receipt",
            IdentityError::ReceiptBindingMismatch => "identity.receipt_binding_mismatch",
            IdentityError::ReceiptDomainMismatch => "identity.receipt_domain_mismatch",
            IdentityError::DomainNotIssuableBySession => "identity.domain_not_issuable_by_session",
            IdentityError::ReceiptIssuerNotLive => "identity.receipt_issuer_not_live",
            IdentityError::ReceiptExpired => "identity.receipt_expired",
        }
    }
}

impl std::fmt::Display for IdentityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // write_str, not write!: the v1 lint false positive was on the
        // write! macro, and the stable contract surface is code() anyway.
        f.write_str(self.code())
    }
}

impl std::error::Error for IdentityError {}

trait EntropySource {
    fn fill(&mut self, buf: &mut [u8]) -> Result<(), IdentityError>;
}

trait Clock {
    fn wall_seconds(&self) -> u64;
    fn monotonic_seconds(&self) -> u64;
}

/// The authorized platform boundary. This module, and only this module,
/// touches the operating system (entropy device, wall clock). On
/// integration it requires a narrowly scoped boundary-lint exception for
/// this file, with lint regression tests — not a global weakening.
#[derive(Debug, Clone)]
struct Policy {
    max_sessions: usize,
    max_receipts: usize,
    max_principal_auths: usize,
    max_revoked_sessions_retained: usize,
    max_principal_ttl_seconds: u64,
    max_session_ttl_seconds: u64,
    max_receipt_ttl_seconds: u64,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            max_sessions: 1024,
            max_receipts: 8192,
            max_principal_auths: 4096,
            max_revoked_sessions_retained: 1024,
            max_principal_ttl_seconds: 300,
            max_session_ttl_seconds: 3600,
            max_receipt_ttl_seconds: 900,
        }
    }
}

/// Startup enrollment for one principal: who they are, the credential the
/// ingress boundary will check, and the roles they are authorized for.
/// Supplied only as trusted startup configuration.
struct PrincipalEnrollment {
    principal_id: String,
    uid: u32,
    roles: Vec<Role>,
    #[cfg(test)]
    credential: Vec<u8>,
}

impl PrincipalEnrollment {
    #[cfg(test)]
    fn new(
        principal_id: impl Into<String>,
        credential: impl AsRef<[u8]>,
        roles: &[Role],
    ) -> Result<Self, IdentityError> {
        let principal_id = principal_id.into();
        let uid = match principal_id.as_str() {
            "operator-1" => 1001,
            "observer-1" => 1002,
            "dual-1" => 1003,
            "admin-1" => 1004,
            _ => return Err(IdentityError::InvalidEnrollment),
        };
        Ok(Self {
            principal_id,
            uid,
            roles: roles.to_vec(),
            credential: credential.as_ref().to_vec(),
        })
    }
}

/// Parse root-administered, secret-free enrollment: numeric-host-uid principal role.
/// No UID may hold multiple production roles.
fn parse_enrollments(
    text: &str,
    service_uid: u32,
) -> Result<Vec<PrincipalEnrollment>, IdentityError> {
    let mut enrollments: Vec<PrincipalEnrollment> = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let mut fields = line.split_whitespace();
        let uid: u32 = fields
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or(IdentityError::InvalidEnrollment)?;
        let principal_id = fields.next().ok_or(IdentityError::InvalidEnrollment)?;
        let role = match fields.next() {
            Some("operator") => Role::Operator,
            Some("observer") => Role::Observer,
            Some("identity_admin") => Role::IdentityAdmin,
            _ => return Err(IdentityError::InvalidEnrollment),
        };
        if fields.next().is_some()
            || uid == 0
            || uid == service_uid
            || uid == u32::MAX
            || principal_id.len() > 64
            || !principal_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            || enrollments.len() >= 1024
            || enrollments
                .iter()
                .any(|e| e.uid == uid || e.principal_id == principal_id)
        {
            return Err(IdentityError::InvalidEnrollment);
        }
        enrollments.push(PrincipalEnrollment {
            principal_id: principal_id.to_owned(),
            uid,
            roles: vec![role],
            #[cfg(test)]
            credential: Vec::new(),
        });
    }
    if enrollments.is_empty() {
        return Err(IdentityError::InvalidEnrollment);
    }
    Ok(enrollments)
}

/// Proof that a principal authenticated at the ingress boundary. Opaque:
/// private fields, minted only by `AuthoritySystem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedPrincipal {
    principal_id: String,
    serial: u64,
    instance_id: [u8; AUTHORITY_ID_BYTES],
    expires_at: u64,
}

impl AuthenticatedPrincipal {
    pub fn principal_id(&self) -> &str {
        &self.principal_id
    }
    pub fn serial(&self) -> u64 {
        self.serial
    }
}

/// Bearer credential for a session, returned once at issuance. Not
/// cloneable by design; the registry stores only its digest.
struct SessionCredential {
    token: [u8; SESSION_CREDENTIAL_BYTES],
}

impl SessionCredential {
    fn expose_for_transport(&self) -> &[u8; SESSION_CREDENTIAL_BYTES] {
        &self.token
    }
}

impl std::fmt::Debug for SessionCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SessionCredential([REDACTED])")
    }
}

/// An authenticated session identity, bound to a principal, a session,
/// and this authority instance. Opaque, Authority-minted only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedIdentity {
    principal_id: String,
    session_id: [u8; SESSION_ID_BYTES],
    role: Role,
    session_serial: u64,
    instance_id: [u8; AUTHORITY_ID_BYTES],
}

impl AuthenticatedIdentity {
    pub fn principal_id(&self) -> &str {
        &self.principal_id
    }
    pub fn role(&self) -> Role {
        self.role
    }
    pub fn session_serial(&self) -> u64 {
        self.session_serial
    }
}

/// A registry-backed receipt. Every field is compared against the
/// registry record at validation. Opaque, Authority-minted only.
///
/// A receipt attests only that an authorized issuer issued it under a
/// live session for an exact binding. It does NOT establish that the
/// underlying observation is true: an observer's receipt is not proof of
/// the observation. Phase 197.3 must establish truth independently
/// through its authorized verification path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    serial: u64,
    instance_id: [u8; AUTHORITY_ID_BYTES],
    principal_id: String,
    session_id: [u8; SESSION_ID_BYTES],
    session_serial: u64,
    domain: ReceiptDomain,
    binding: ReceiptBinding,
    issued_at: u64,
    expires_at: u64,
}

impl Receipt {
    pub fn serial(&self) -> u64 {
        self.serial
    }
    pub fn domain(&self) -> ReceiptDomain {
        self.domain
    }
    pub fn domain_tag(&self) -> &'static str {
        self.domain.tag()
    }
    pub fn binding(&self) -> &ReceiptBinding {
        &self.binding
    }
    /// Expiry, in the authority's monotonic domain.
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
    /// Issuance time, in the wall-clock (audit) domain.
    pub fn issued_at(&self) -> u64 {
        self.issued_at
    }
}

struct PrincipalRecord {
    uid: u32,
    #[cfg(test)]
    credential_digest: Digest,
    roles: Vec<Role>,
    revoked: bool,
}

struct PrincipalAuthRecord {
    principal_id: String,
    expires_at: u64,
}

struct SessionRecord {
    principal_id: String,
    token_digest: Digest,
    role: Role,
    serial: u64,
    expires_at: u64,
    revoked: bool,
}

struct ReceiptRecord {
    instance_id: [u8; AUTHORITY_ID_BYTES],
    principal_id: String,
    session_id: [u8; SESSION_ID_BYTES],
    session_serial: u64,
    domain: ReceiptDomain,
    binding: ReceiptBinding,
    issued_at: u64,
    expires_at: u64,
}

fn digest_bytes_match(a: &Digest, b: &Digest) -> bool {
    // No early exit. No stronger timing property is claimed.
    let mut diff: u8 = 0;
    for (a, b) in a.as_str().bytes().zip(b.as_str().bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}

struct AuthoritySystem {
    entropy: Box<dyn EntropySource>,
    clock: Box<dyn Clock>,
    instance_id: [u8; AUTHORITY_ID_BYTES],
    policy: Policy,
    principals: HashMap<String, PrincipalRecord>,
    principal_auths: HashMap<u64, PrincipalAuthRecord>,
    sessions: HashMap<[u8; SESSION_ID_BYTES], SessionRecord>,
    receipts: HashMap<u64, ReceiptRecord>,
    next_serial: u64,
    wall_high_water_seconds: u64,
    monotonic_high_water_seconds: u64,
}

impl AuthoritySystem {
    fn internal_new(
        entropy: Box<dyn EntropySource>,
        clock: Box<dyn Clock>,
        policy: Policy,
        instance_id: [u8; AUTHORITY_ID_BYTES],
        enrollments: Vec<PrincipalEnrollment>,
    ) -> Self {
        let mut principals = HashMap::new();
        for enrollment in enrollments {
            principals.insert(
                enrollment.principal_id,
                PrincipalRecord {
                    uid: enrollment.uid,
                    #[cfg(test)]
                    credential_digest: Digest::of_bytes(&enrollment.credential),
                    roles: enrollment.roles,
                    revoked: false,
                },
            );
        }
        AuthoritySystem {
            entropy,
            clock,
            instance_id,
            policy,
            principals,
            principal_auths: HashMap::new(),
            sessions: HashMap::new(),
            receipts: HashMap::new(),
            next_serial: 1,
            wall_high_water_seconds: 0,
            monotonic_high_water_seconds: 0,
        }
    }

    /// Monotonic domain: governs all live expiration (principal, session,
    /// receipt). It advances with real elapsed time even when the wall
    /// clock stalls or moves backward, and a defensive high-water mark
    /// keeps a misbehaving clock source from moving it backward either.
    fn monotonic_now(&mut self) -> u64 {
        let reported = self.clock.monotonic_seconds();
        if reported > self.monotonic_high_water_seconds {
            self.monotonic_high_water_seconds = reported;
        }
        self.monotonic_high_water_seconds
    }

    /// Wall domain: audit timestamps only. Never used for expiration.
    fn wall_now(&mut self) -> u64 {
        let reported = self.clock.wall_seconds();
        if reported > self.wall_high_water_seconds {
            self.wall_high_water_seconds = reported;
        }
        self.wall_high_water_seconds
    }

    fn take_serial(&mut self) -> Result<u64, IdentityError> {
        if self.next_serial == u64::MAX {
            return Err(IdentityError::SerialExhausted);
        }
        let serial = self.next_serial;
        self.next_serial += 1;
        Ok(serial)
    }

    fn prune_expired(&mut self, now: u64) {
        self.sessions.retain(|_, s| now < s.expires_at);
        self.receipts.retain(|_, r| now < r.expires_at);
        self.principal_auths.retain(|_, a| now < a.expires_at);
        // Bound the revoked-session registry: once the retained cap is
        // exceeded, the earliest-expiring revoked records are dropped.
        // A dropped record reads as UnknownCredential afterwards — still
        // a rejection, never an acceptance.
        let mut revoked: Vec<([u8; SESSION_ID_BYTES], u64)> = self
            .sessions
            .iter()
            .filter(|(_, s)| s.revoked)
            .map(|(id, s)| (*id, s.expires_at))
            .collect();
        if revoked.len() > self.policy.max_revoked_sessions_retained {
            revoked.sort_unstable_by_key(|(id, expires_at)| (*expires_at, *id));
            let excess = revoked.len() - self.policy.max_revoked_sessions_retained;
            for (id, _) in revoked.iter().take(excess) {
                self.sessions.remove(id);
            }
        }
    }

    /// Authenticate an enrolled principal against its enrolled credential.
    /// Unknown principals and wrong credentials return the same error.
    #[cfg(test)]
    fn authenticate_principal(
        &mut self,
        principal_id: &str,
        credential: &[u8],
    ) -> Result<AuthenticatedPrincipal, IdentityError> {
        let record = self
            .principals
            .get(principal_id)
            .ok_or(IdentityError::UnknownCredential)?;
        let presented = Digest::of_bytes(credential);
        if !digest_bytes_match(&record.credential_digest, &presented) {
            return Err(IdentityError::UnknownCredential);
        }
        self.authenticate_enrolled(principal_id)
    }

    fn authenticate_peer(
        &mut self,
        peer: &platform::AuthenticatedPeer,
    ) -> Result<(AuthenticatedPrincipal, Role), IdentityError> {
        let (principal_id, role) = self
            .principals
            .iter()
            .find(|(_, record)| record.uid == peer.uid())
            .and_then(|(id, record)| {
                if record.roles.len() == 1 {
                    Some((id.clone(), record.roles[0]))
                } else {
                    None
                }
            })
            .ok_or(IdentityError::UnknownCredential)?;
        Ok((self.authenticate_enrolled(&principal_id)?, role))
    }

    fn authenticate_enrolled(
        &mut self,
        principal_id: &str,
    ) -> Result<AuthenticatedPrincipal, IdentityError> {
        let now = self.monotonic_now();
        let record = self
            .principals
            .get(principal_id)
            .ok_or(IdentityError::UnknownCredential)?;
        if record.revoked {
            return Err(IdentityError::PrincipalRevoked);
        }
        self.prune_expired(now);
        if self.principal_auths.len() >= self.policy.max_principal_auths {
            return Err(IdentityError::CapacityExceeded);
        }
        let serial = self.take_serial()?;
        let expires_at = now.saturating_add(self.policy.max_principal_ttl_seconds);
        self.principal_auths.insert(
            serial,
            PrincipalAuthRecord {
                principal_id: principal_id.to_string(),
                expires_at,
            },
        );
        Ok(AuthenticatedPrincipal {
            principal_id: principal_id.to_string(),
            serial,
            instance_id: self.instance_id,
            expires_at,
        })
    }

    fn validate_principal(
        &self,
        principal: &AuthenticatedPrincipal,
        now: u64,
    ) -> Result<(), IdentityError> {
        if principal.instance_id != self.instance_id {
            return Err(IdentityError::AuthorityMismatch);
        }
        let auth = self
            .principal_auths
            .get(&principal.serial)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if auth.principal_id != principal.principal_id || principal.expires_at != auth.expires_at {
            return Err(IdentityError::IdentityBindingMismatch);
        }
        if now >= auth.expires_at {
            return Err(IdentityError::PrincipalExpired);
        }
        let record = self
            .principals
            .get(&principal.principal_id)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if record.revoked {
            return Err(IdentityError::PrincipalRevoked);
        }
        Ok(())
    }

    /// Issue a session to an authenticated principal, for a role the
    /// principal is enrolled for. Issuing a replacement session for the
    /// same principal and role revokes the previous one.
    pub fn issue_session(
        &mut self,
        principal: &AuthenticatedPrincipal,
        role: Role,
        requested_ttl_seconds: u64,
    ) -> Result<([u8; SESSION_ID_BYTES], SessionCredential), IdentityError> {
        let now = self.monotonic_now();
        self.validate_principal(principal, now)?;
        let record = self
            .principals
            .get(&principal.principal_id)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if !record.roles.contains(&role) {
            return Err(IdentityError::RoleNotAuthorized { role });
        }
        if requested_ttl_seconds == 0 || requested_ttl_seconds > self.policy.max_session_ttl_seconds
        {
            return Err(IdentityError::InvalidLifetime);
        }
        self.prune_expired(now);
        // Capacity is measured excluding the session this issuance would
        // replace, and the existing session is NOT touched yet: if any
        // step below fails (entropy, collision, serial), the caller's
        // current session survives the failed replacement.
        let live_excluding_replaced = self
            .sessions
            .values()
            .filter(|s| !s.revoked && !(s.principal_id == principal.principal_id && s.role == role))
            .count();
        if live_excluding_replaced >= self.policy.max_sessions {
            return Err(IdentityError::CapacityExceeded);
        }
        let mut session_id = [0u8; SESSION_ID_BYTES];
        let mut found = false;
        for _ in 0..SESSION_ID_ATTEMPTS {
            self.entropy.fill(&mut session_id)?;
            if !self.sessions.contains_key(&session_id) {
                found = true;
                break;
            }
        }
        if !found {
            return Err(IdentityError::SessionCollision);
        }
        let mut token = [0u8; SESSION_CREDENTIAL_BYTES];
        self.entropy.fill(&mut token)?;
        let serial = self.take_serial()?;
        // Replacement takes effect only now, with the new session fully
        // constructed and ready to insert.
        for session in self.sessions.values_mut() {
            if session.principal_id == principal.principal_id && session.role == role {
                session.revoked = true;
            }
        }
        self.sessions.insert(
            session_id,
            SessionRecord {
                principal_id: principal.principal_id.clone(),
                token_digest: Digest::of_bytes(&token),
                role,
                serial,
                expires_at: now.saturating_add(requested_ttl_seconds),
                revoked: false,
            },
        );
        self.prune_expired(now);
        Ok((session_id, SessionCredential { token }))
    }

    /// Authenticate a session credential. The primary probe surface: an
    /// invented credential has no registry entry and fails.
    pub fn authenticate_session(
        &mut self,
        session_id: &[u8; SESSION_ID_BYTES],
        presented_token: &[u8; SESSION_CREDENTIAL_BYTES],
        required_role: Role,
    ) -> Result<AuthenticatedIdentity, IdentityError> {
        let now = self.monotonic_now();
        let record = self
            .sessions
            .get(session_id)
            .ok_or(IdentityError::UnknownCredential)?;
        let presented = Digest::of_bytes(presented_token);
        if !digest_bytes_match(&record.token_digest, &presented) {
            return Err(IdentityError::UnknownCredential);
        }
        if record.revoked {
            return Err(IdentityError::SessionRevoked);
        }
        if now >= record.expires_at {
            return Err(IdentityError::SessionExpired);
        }
        if record.role != required_role {
            return Err(IdentityError::RoleMismatch {
                required: required_role,
                presented: record.role,
            });
        }
        Ok(AuthenticatedIdentity {
            principal_id: record.principal_id.clone(),
            session_id: *session_id,
            role: record.role,
            session_serial: record.serial,
            instance_id: self.instance_id,
        })
    }

    /// Revocation is itself an authoritative act: the revoker must be a
    /// live authenticated principal enrolled for the IdentityAdmin role.
    /// Ordinary Operator authority — permission to authorize harness
    /// actions — does NOT confer identity administration. Ordinary
    /// runtime callers cannot mutate the registry's revocation state
    /// directly.
    fn authorize_revoker(&mut self, revoker: &AuthenticatedPrincipal) -> Result<(), IdentityError> {
        let now = self.monotonic_now();
        self.validate_principal(revoker, now)?;
        let record = self
            .principals
            .get(&revoker.principal_id)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if !record.roles.contains(&Role::IdentityAdmin) {
            return Err(IdentityError::RoleNotAuthorized {
                role: Role::IdentityAdmin,
            });
        }
        Ok(())
    }

    #[allow(dead_code)] // Administrative transport is not activated in this phase.
    fn revoke_session(
        &mut self,
        revoker: &AuthenticatedPrincipal,
        session_id: &[u8; SESSION_ID_BYTES],
    ) -> Result<(), IdentityError> {
        self.authorize_revoker(revoker)?;
        let record = self
            .sessions
            .get_mut(session_id)
            .ok_or(IdentityError::UnknownCredential)?;
        record.revoked = true;
        let now = self.monotonic_now();
        self.prune_expired(now);
        Ok(())
    }

    #[allow(dead_code)] // Administrative transport is not activated in this phase.
    fn revoke_principal(
        &mut self,
        revoker: &AuthenticatedPrincipal,
        principal_id: &str,
    ) -> Result<(), IdentityError> {
        self.authorize_revoker(revoker)?;
        let record = self
            .principals
            .get_mut(principal_id)
            .ok_or(IdentityError::UnknownCredential)?;
        record.revoked = true;
        for session in self.sessions.values_mut() {
            if session.principal_id == principal_id {
                session.revoked = true;
            }
        }
        let now = self.monotonic_now();
        self.prune_expired(now);
        Ok(())
    }

    /// Issue a receipt. The domain decides which role may issue; the
    /// identity is checked field-by-field against the session registry,
    /// and receipt expiry is capped at the issuing session's expiry.
    #[allow(dead_code)] // Domain-specific consumers are gated by later phases.
    fn issue_receipt(
        &mut self,
        identity: &AuthenticatedIdentity,
        domain: ReceiptDomain,
        binding: ReceiptBinding,
        requested_ttl_seconds: u64,
    ) -> Result<Receipt, IdentityError> {
        let required = domain
            .required_role()
            .ok_or(IdentityError::DomainNotIssuableBySession)?;
        if identity.instance_id != self.instance_id {
            return Err(IdentityError::AuthorityMismatch);
        }
        if identity.role != required {
            return Err(IdentityError::RoleMismatch {
                required,
                presented: identity.role,
            });
        }
        let now = self.monotonic_now();
        let session = self
            .sessions
            .get(&identity.session_id)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if session.principal_id != identity.principal_id
            || session.serial != identity.session_serial
            || session.role != identity.role
        {
            return Err(IdentityError::IdentityBindingMismatch);
        }
        if session.revoked {
            return Err(IdentityError::SessionRevoked);
        }
        if now >= session.expires_at {
            return Err(IdentityError::SessionExpired);
        }
        if requested_ttl_seconds == 0 || requested_ttl_seconds > self.policy.max_receipt_ttl_seconds
        {
            return Err(IdentityError::InvalidLifetime);
        }
        let session_expires_at = session.expires_at;
        let issued_at_wall = self.wall_now();
        let expires_at = now
            .saturating_add(requested_ttl_seconds)
            .min(session_expires_at);
        self.prune_expired(now);
        if self.receipts.len() >= self.policy.max_receipts {
            return Err(IdentityError::CapacityExceeded);
        }
        let serial = self.take_serial()?;
        self.receipts.insert(
            serial,
            ReceiptRecord {
                instance_id: self.instance_id,
                principal_id: identity.principal_id.clone(),
                session_id: identity.session_id,
                session_serial: identity.session_serial,
                domain,
                binding: binding.clone(),
                issued_at: issued_at_wall,
                expires_at,
            },
        );
        Ok(Receipt {
            serial,
            instance_id: self.instance_id,
            principal_id: identity.principal_id.clone(),
            session_id: identity.session_id,
            session_serial: identity.session_serial,
            domain,
            binding,
            issued_at: issued_at_wall,
            expires_at,
        })
    }

    /// Validate a receipt against the exact domain and binding expected.
    /// Foreign-authority receipts are rejected before registry lookup;
    /// every receipt field is then compared with its registry record,
    /// and the issuing session must still be live and unexpired.
    #[allow(dead_code)] // Domain-specific consumers are gated by later phases.
    fn validate_receipt(
        &mut self,
        receipt: &Receipt,
        expected_domain: ReceiptDomain,
        expected_binding: &ReceiptBinding,
    ) -> Result<(), IdentityError> {
        if receipt.instance_id != self.instance_id {
            return Err(IdentityError::AuthorityMismatch);
        }
        let (
            record_domain,
            fields_match,
            record_binding,
            record_expires_at,
            record_session_id,
            record_principal_id,
            record_session_serial,
        ) = {
            let record = self
                .receipts
                .get(&receipt.serial)
                .ok_or(IdentityError::UnknownReceipt)?;
            let fields_match = record.instance_id == receipt.instance_id
                && record.principal_id == receipt.principal_id
                && record.session_id == receipt.session_id
                && record.session_serial == receipt.session_serial
                && record.binding == receipt.binding
                && record.issued_at == receipt.issued_at
                && record.expires_at == receipt.expires_at;
            (
                record.domain,
                fields_match,
                record.binding.clone(),
                record.expires_at,
                record.session_id,
                record.principal_id.clone(),
                record.session_serial,
            )
        };
        if record_domain != expected_domain || receipt.domain != expected_domain {
            return Err(IdentityError::ReceiptDomainMismatch);
        }
        if !fields_match || record_binding != *expected_binding {
            return Err(IdentityError::ReceiptBindingMismatch);
        }
        let now = self.monotonic_now();
        if now >= record_expires_at {
            return Err(IdentityError::ReceiptExpired);
        }
        let issuer = self
            .sessions
            .get(&record_session_id)
            .ok_or(IdentityError::ReceiptIssuerNotLive)?;
        // The live session at this identifier must be the ORIGINAL
        // issuing session: same principal, same session serial, and a
        // role permitted for the receipt's domain. A revoked session
        // record can be evicted under the retention cap and its
        // identifier later reused by an unrelated session; identifier
        // liveness alone must never resurrect the receipt.
        let issuer_is_original = issuer.principal_id == record_principal_id
            && issuer.serial == record_session_serial
            && ReceiptDomain::required_role(record_domain) == Some(issuer.role);
        if issuer.revoked || now >= issuer.expires_at || !issuer_is_original {
            return Err(IdentityError::ReceiptIssuerNotLive);
        }
        Ok(())
    }

    /// Independence is a property of principals, not sessions: two
    /// sessions held by one principal are never independent. Both
    /// identities are fully validated first — authority membership,
    /// registry binding, liveness, and revocation — so a stale, revoked,
    /// or foreign identity yields an error, never an independence claim.
    #[allow(dead_code)] // Phase 197.5 consumes this primitive.
    fn principals_are_independent(
        &mut self,
        a: &AuthenticatedIdentity,
        b: &AuthenticatedIdentity,
    ) -> Result<bool, IdentityError> {
        let now = self.monotonic_now();
        self.validate_identity_at(a, now)?;
        self.validate_identity_at(b, now)?;
        Ok(a.principal_id != b.principal_id)
    }

    fn validate_identity_at(
        &self,
        identity: &AuthenticatedIdentity,
        now: u64,
    ) -> Result<(), IdentityError> {
        if identity.instance_id != self.instance_id {
            return Err(IdentityError::AuthorityMismatch);
        }
        let session = self
            .sessions
            .get(&identity.session_id)
            .ok_or(IdentityError::IdentityBindingMismatch)?;
        if session.principal_id != identity.principal_id
            || session.serial != identity.session_serial
            || session.role != identity.role
        {
            return Err(IdentityError::IdentityBindingMismatch);
        }
        if session.revoked {
            return Err(IdentityError::SessionRevoked);
        }
        if now >= session.expires_at {
            return Err(IdentityError::SessionExpired);
        }
        Ok(())
    }
}

/// Start the fixed-path local authority service. Returns no authority object.
///
/// External consumers cannot access the mutable issuer or construct a receipt.
///
/// ```compile_fail,E0603
/// use ajentic_core::authority::identity::AuthoritySystem;
/// ```
///
/// ```compile_fail,E0451
/// use ajentic_core::authority::identity::AuthenticatedIdentity;
/// let _ = AuthenticatedIdentity {
///     principal_id: String::new(), session_id: [0; 16],
///     role: ajentic_core::authority::identity::Role::Operator,
///     session_serial: 0, instance_id: [0; 16],
/// };
/// ```
pub fn run_identity_service() -> Result<(), IdentityError> {
    platform::serve()
}

impl AuthoritySystem {
    fn authenticate_request(
        &mut self,
        peer: &platform::AuthenticatedPeer,
    ) -> Result<Role, IdentityError> {
        let (principal, role) = self.authenticate_peer(peer)?;
        // The demonstration request owns no portable credential; discard the
        // principal proof and session before returning the display projection.
        let result = self.issue_session(&principal, role, 60);
        self.principal_auths.remove(&principal.serial);
        let (session_id, credential) = result?;
        let result =
            self.authenticate_session(&session_id, credential.expose_for_transport(), role);
        self.sessions.remove(&session_id);
        result.map(|identity| identity.role())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    struct CounterEntropy(u8);
    impl EntropySource for CounterEntropy {
        fn fill(&mut self, buf: &mut [u8]) -> Result<(), IdentityError> {
            for byte in buf.iter_mut() {
                self.0 = self.0.wrapping_add(1);
                *byte = self.0;
            }
            Ok(())
        }
    }

    struct ScriptEntropy {
        script: VecDeque<[u8; SESSION_CREDENTIAL_BYTES]>,
        counter: u8,
    }
    impl EntropySource for ScriptEntropy {
        fn fill(&mut self, buf: &mut [u8]) -> Result<(), IdentityError> {
            if let Some(chunk) = self.script.pop_front() {
                buf.copy_from_slice(&chunk[..buf.len()]);
                return Ok(());
            }
            for byte in buf.iter_mut() {
                self.counter = self.counter.wrapping_add(1);
                *byte = self.counter;
            }
            Ok(())
        }
    }

    struct FailingEntropy;
    impl EntropySource for FailingEntropy {
        fn fill(&mut self, _buf: &mut [u8]) -> Result<(), IdentityError> {
            Err(IdentityError::EntropyUnavailable)
        }
    }

    #[derive(Clone)]
    struct ManualClock {
        wall: Rc<Cell<u64>>,
        mono: Rc<Cell<u64>>,
    }
    impl ManualClock {
        fn at(t: u64) -> Self {
            ManualClock {
                wall: Rc::new(Cell::new(t)),
                mono: Rc::new(Cell::new(t)),
            }
        }
        fn handles(&self) -> (Rc<Cell<u64>>, Rc<Cell<u64>>) {
            (self.wall.clone(), self.mono.clone())
        }
    }
    impl Clock for ManualClock {
        fn wall_seconds(&self) -> u64 {
            self.wall.get()
        }
        fn monotonic_seconds(&self) -> u64 {
            self.mono.get()
        }
    }

    fn policy() -> Policy {
        Policy {
            max_sessions: 1024,
            max_receipts: 8192,
            max_principal_auths: 4096,
            max_revoked_sessions_retained: 1024,
            max_principal_ttl_seconds: 3600,
            max_session_ttl_seconds: 3600,
            max_receipt_ttl_seconds: 3600,
        }
    }

    fn enrollments() -> Vec<PrincipalEnrollment> {
        vec![
            PrincipalEnrollment::new("operator-1", b"operator-secret", &[Role::Operator]).unwrap(),
            PrincipalEnrollment::new("observer-1", b"observer-secret", &[Role::Observer]).unwrap(),
            PrincipalEnrollment::new("dual-1", b"dual-secret", &[Role::Operator, Role::Observer])
                .unwrap(),
            PrincipalEnrollment::new("admin-1", b"admin-secret", &[Role::IdentityAdmin]).unwrap(),
        ]
    }

    fn system(clock: ManualClock) -> AuthoritySystem {
        AuthoritySystem::internal_new(
            Box::new(CounterEntropy(0)),
            Box::new(clock),
            policy(),
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        )
    }

    fn admin_revoker(sys: &mut AuthoritySystem) -> AuthenticatedPrincipal {
        sys.authenticate_principal("admin-1", b"admin-secret")
            .unwrap()
    }

    fn binding(run: &str) -> ReceiptBinding {
        ReceiptBinding::new(
            run,
            Digest::of_bytes(&[7u8; 32]),
            "export-candidate",
            Digest::of_bytes(&[9u8; 32]),
        )
        .unwrap()
    }

    fn session_for(
        sys: &mut AuthoritySystem,
        principal_id: &str,
        credential: &[u8],
        role: Role,
    ) -> (
        [u8; SESSION_ID_BYTES],
        SessionCredential,
        AuthenticatedIdentity,
    ) {
        let principal = sys
            .authenticate_principal(principal_id, credential)
            .unwrap();
        let (id, cred) = sys.issue_session(&principal, role, 600).unwrap();
        let identity = sys
            .authenticate_session(&id, cred.expose_for_transport(), role)
            .unwrap();
        (id, cred, identity)
    }

    #[test]
    fn unauthenticated_principal_gets_no_session() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        assert_eq!(
            sys.authenticate_principal("operator-1", b"wrong")
                .unwrap_err(),
            IdentityError::UnknownCredential
        );
        assert_eq!(
            sys.authenticate_principal("nobody", b"operator-secret")
                .unwrap_err(),
            IdentityError::UnknownCredential
        );
    }

    #[test]
    fn principal_cannot_take_a_role_it_is_not_enrolled_for() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let observer = sys
            .authenticate_principal("observer-1", b"observer-secret")
            .unwrap();
        assert_eq!(
            sys.issue_session(&observer, Role::Operator, 600)
                .unwrap_err(),
            IdentityError::RoleNotAuthorized {
                role: Role::Operator
            }
        );
        let operator = sys
            .authenticate_principal("operator-1", b"operator-secret")
            .unwrap();
        assert_eq!(
            sys.issue_session(&operator, Role::Observer, 600)
                .unwrap_err(),
            IdentityError::RoleNotAuthorized {
                role: Role::Observer
            }
        );
    }

    #[test]
    fn receipt_issuance_enforces_domain_roles() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (_, _, operator) =
            session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        assert_eq!(
            sys.issue_receipt(
                &operator,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap_err(),
            IdentityError::RoleMismatch {
                required: Role::Observer,
                presented: Role::Operator,
            }
        );
        assert!(sys
            .issue_receipt(
                &operator,
                ReceiptDomain::Authorization,
                binding("run-1"),
                300
            )
            .is_ok());
        let (_, _, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        assert_eq!(
            sys.issue_receipt(
                &observer,
                ReceiptDomain::Authorization,
                binding("run-1"),
                300
            )
            .unwrap_err(),
            IdentityError::RoleMismatch {
                required: Role::Operator,
                presented: Role::Observer,
            }
        );
        assert!(sys
            .issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .is_ok());
        assert_eq!(
            sys.issue_receipt(
                &observer,
                ReceiptDomain::ContextClassification,
                binding("run-1"),
                300,
            )
            .unwrap_err(),
            IdentityError::DomainNotIssuableBySession
        );
    }

    #[test]
    fn foreign_authority_receipt_is_rejected() {
        let clock_a = ManualClock::at(1_000);
        let clock_b = ManualClock::at(1_000);
        let mut a = system(clock_a);
        let mut b = AuthoritySystem::internal_new(
            Box::new(CounterEntropy(0)),
            Box::new(clock_b),
            policy(),
            [43u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let (_, _, observer_a) =
            session_for(&mut a, "observer-1", b"observer-secret", Role::Observer);
        let receipt_a = a
            .issue_receipt(
                &observer_a,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap();
        // Give B an equivalent record of its own, so serial and binding
        // both have plausible matches there. Instance binding must still
        // reject A's receipt.
        let (_, _, observer_b) =
            session_for(&mut b, "observer-1", b"observer-secret", Role::Observer);
        let _receipt_b = b
            .issue_receipt(
                &observer_b,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap();
        assert_eq!(
            b.validate_receipt(
                &receipt_a,
                ReceiptDomain::OutcomeVerification,
                &binding("run-1"),
            )
            .unwrap_err(),
            IdentityError::AuthorityMismatch
        );
    }

    #[test]
    fn receipt_expires_and_dies_with_session() {
        let clock = ManualClock::at(1_000);
        let (_wall, mono) = clock.handles();
        let mut sys = system(clock);
        let (id, _, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        let receipt = sys
            .issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap();
        mono.set(1_200);
        let revoker = admin_revoker(&mut sys);
        sys.revoke_session(&revoker, &id).unwrap();
        assert_eq!(
            sys.validate_receipt(
                &receipt,
                ReceiptDomain::OutcomeVerification,
                &binding("run-1")
            )
            .unwrap_err(),
            IdentityError::ReceiptIssuerNotLive
        );
    }

    #[test]
    fn receipt_expiry_is_capped_at_session_expiry() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (_, _, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        // Session issued at 1000 with ttl 600 (see session_for): expiry 1600.
        let receipt = sys
            .issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                3600,
            )
            .unwrap();
        assert_eq!(receipt.expires_at(), 1_600);
    }

    #[test]
    fn clock_rollback_cannot_resurrect_expired_session() {
        let clock = ManualClock::at(1_000);
        let (wall, mono) = clock.handles();
        let mut sys = system(clock);
        let (id, cred, _) = session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        // Real elapsed time passes: both domains advance, session expires.
        wall.set(1_700);
        mono.set(1_700);
        assert_eq!(
            sys.authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
                .unwrap_err(),
            IdentityError::SessionExpired
        );
        // The wall clock is rolled back. Expiration follows the monotonic
        // domain, so the session stays expired.
        wall.set(1_000);
        assert_eq!(
            sys.authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
                .unwrap_err(),
            IdentityError::SessionExpired
        );
    }

    #[test]
    fn stalled_wall_clock_cannot_delay_expiration() {
        let clock = ManualClock::at(1_000);
        let (_wall, mono) = clock.handles();
        let mut sys = system(clock);
        let (id, cred, _) = session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        // Wall clock never advances past issuance. Monotonic time does.
        mono.set(1_599);
        assert!(sys
            .authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
            .is_ok());
        // Expiration boundary: session issued at 1000, ttl 600, expiry 1600.
        mono.set(1_600);
        assert_eq!(
            sys.authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
                .unwrap_err(),
            IdentityError::SessionExpired
        );
    }

    #[test]
    fn revoked_session_identity_cannot_issue_receipts() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (id, _cred, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        let revoker = admin_revoker(&mut sys);
        sys.revoke_session(&revoker, &id).unwrap();
        assert_eq!(
            sys.issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap_err(),
            IdentityError::SessionRevoked
        );
    }

    #[test]
    fn receipt_from_evicted_and_reused_session_id_stays_rejected() {
        // Scripted entropy: the observer session gets identifier 0xAA..;
        // after it is revoked and evicted, an operator session is issued
        // the SAME identifier. The original observer receipt must remain
        // rejected: identifier liveness is not issuer identity.
        // ScriptEntropy chunks are credential-sized; the session-id fill
        // consumes the first SESSION_ID_BYTES of its chunk, so one 0xAA
        // chunk yields the same session identifier both times.
        let reused_chunk = [0xAAu8; SESSION_CREDENTIAL_BYTES];
        let reused_id = [0xAAu8; SESSION_ID_BYTES];
        let script: Vec<[u8; SESSION_CREDENTIAL_BYTES]> = vec![
            reused_chunk, // observer session id
            [0xBBu8; 32], // observer token
            reused_chunk, // operator session id: deliberate reuse
            [0xCCu8; 32], // operator token
        ];
        let clock = ManualClock::at(1_000);
        let mut small = policy();
        small.max_revoked_sessions_retained = 0;
        let mut sys = AuthoritySystem::internal_new(
            Box::new(ScriptEntropy {
                script: script.into(),
                counter: 0,
            }),
            Box::new(clock),
            small,
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let (observer_session_id, _cred, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        assert_eq!(observer_session_id, reused_id);
        let receipt = sys
            .issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap();
        let revoker = admin_revoker(&mut sys);
        sys.revoke_session(&revoker, &observer_session_id).unwrap();
        // Trigger pruning: the revoked record is evicted (retention cap 0).
        let operator = sys
            .authenticate_principal("operator-1", b"operator-secret")
            .unwrap();
        let (operator_session_id, _ocred) =
            sys.issue_session(&operator, Role::Operator, 600).unwrap();
        assert_eq!(operator_session_id, reused_id);
        // A live session now sits at the original identifier — but it is
        // a different principal, serial, and role. Rejection is required.
        assert_eq!(
            sys.validate_receipt(
                &receipt,
                ReceiptDomain::OutcomeVerification,
                &binding("run-1"),
            )
            .unwrap_err(),
            IdentityError::ReceiptIssuerNotLive
        );
    }

    #[test]
    fn revocation_requires_identity_administration() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (id, cred, _observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        // Neither the observer nor an ordinary operator is an identity
        // administrator: harness-action authority does not administer
        // identities.
        for (name, secret) in [
            ("observer-1", &b"observer-secret"[..]),
            ("operator-1", &b"operator-secret"[..]),
        ] {
            let auth = sys.authenticate_principal(name, secret).unwrap();
            assert_eq!(
                sys.revoke_session(&auth, &id).unwrap_err(),
                IdentityError::RoleNotAuthorized {
                    role: Role::IdentityAdmin
                }
            );
        }
        // Session is untouched by the unauthorized attempts.
        assert!(sys
            .authenticate_session(&id, cred.expose_for_transport(), Role::Observer)
            .is_ok());
        let revoker = admin_revoker(&mut sys);
        assert!(sys.revoke_session(&revoker, &id).is_ok());
    }

    #[test]
    fn failed_replacement_preserves_existing_session() {
        struct ToggleEntropy {
            fail: Rc<Cell<bool>>,
            counter: Rc<Cell<u8>>,
        }
        impl EntropySource for ToggleEntropy {
            fn fill(&mut self, buf: &mut [u8]) -> Result<(), IdentityError> {
                if self.fail.get() {
                    return Err(IdentityError::EntropyUnavailable);
                }
                for byte in buf.iter_mut() {
                    let next = self.counter.get().wrapping_add(1);
                    self.counter.set(next);
                    *byte = next;
                }
                Ok(())
            }
        }
        let fail = Rc::new(Cell::new(false));
        let clock = ManualClock::at(1_000);
        let mut sys = AuthoritySystem::internal_new(
            Box::new(ToggleEntropy {
                fail: fail.clone(),
                counter: Rc::new(Cell::new(0)),
            }),
            Box::new(clock),
            policy(),
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let (id, cred, _) = session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        fail.set(true);
        let principal = sys
            .authenticate_principal("operator-1", b"operator-secret")
            .unwrap();
        assert_eq!(
            sys.issue_session(&principal, Role::Operator, 600)
                .unwrap_err(),
            IdentityError::EntropyUnavailable
        );
        fail.set(false);
        assert!(sys
            .authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
            .is_ok());
    }

    #[test]
    fn principal_auth_records_are_bounded() {
        let clock = ManualClock::at(1_000);
        let mut small = policy();
        small.max_principal_auths = 1;
        let mut sys = AuthoritySystem::internal_new(
            Box::new(CounterEntropy(0)),
            Box::new(clock),
            small,
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        assert!(sys
            .authenticate_principal("operator-1", b"operator-secret")
            .is_ok());
        assert_eq!(
            sys.authenticate_principal("observer-1", b"observer-secret")
                .unwrap_err(),
            IdentityError::CapacityExceeded
        );
    }

    #[test]
    fn revoked_session_records_are_bounded() {
        let clock = ManualClock::at(1_000);
        let mut small = policy();
        small.max_revoked_sessions_retained = 0;
        let mut sys = AuthoritySystem::internal_new(
            Box::new(CounterEntropy(0)),
            Box::new(clock),
            small,
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let (id, cred, _) = session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let revoker = admin_revoker(&mut sys);
        sys.revoke_session(&revoker, &id).unwrap();
        // A capacity-triggering operation prunes the revoked record past
        // the retention cap; the credential is still rejected afterwards.
        let _ = sys
            .authenticate_principal("observer-1", b"observer-secret")
            .unwrap();
        assert_eq!(
            sys.authenticate_session(&id, cred.expose_for_transport(), Role::Operator)
                .unwrap_err(),
            IdentityError::UnknownCredential
        );
    }

    #[test]
    fn independence_rejects_revoked_identity() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (op_id, _c, op_identity) =
            session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let (_, _c2, ob_identity) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        let revoker = admin_revoker(&mut sys);
        sys.revoke_session(&revoker, &op_id).unwrap();
        assert_eq!(
            sys.principals_are_independent(&op_identity, &ob_identity)
                .unwrap_err(),
            IdentityError::SessionRevoked
        );
    }

    #[test]
    fn duplicate_session_id_is_regenerated_and_existing_session_preserved() {
        let mut first_id = [0u8; SESSION_CREDENTIAL_BYTES];
        first_id[..SESSION_ID_BYTES].copy_from_slice(&[9u8; SESSION_ID_BYTES]);
        let mut second_token = [0u8; SESSION_CREDENTIAL_BYTES];
        second_token[..SESSION_ID_BYTES].copy_from_slice(&[8u8; SESSION_ID_BYTES]);
        let script = VecDeque::from(vec![
            first_id,                        // session 1 id
            [3u8; SESSION_CREDENTIAL_BYTES], // session 1 token
            first_id,                        // colliding id attempt for session 2
            second_token,                    // regenerated id for session 2
            [4u8; SESSION_CREDENTIAL_BYTES], // session 2 token
        ]);
        let clock = ManualClock::at(1_000);
        let mut sys = AuthoritySystem::internal_new(
            Box::new(ScriptEntropy {
                script,
                counter: 100,
            }),
            Box::new(clock),
            policy(),
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let (id1, cred1, _) =
            session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let observer_principal = sys
            .authenticate_principal("observer-1", b"observer-secret")
            .unwrap();
        let (id2, _cred2) = sys
            .issue_session(&observer_principal, Role::Observer, 600)
            .unwrap();
        assert_eq!(id1, [9u8; SESSION_ID_BYTES]);
        assert_eq!(id2, [8u8; SESSION_ID_BYTES]);
        assert!(sys
            .authenticate_session(&id1, cred1.expose_for_transport(), Role::Operator)
            .is_ok());
    }

    #[test]
    fn session_replacement_rejects_stale_identity() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (old_id, old_cred, old_identity) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        let principal = sys
            .authenticate_principal("observer-1", b"observer-secret")
            .unwrap();
        let _replacement = sys.issue_session(&principal, Role::Observer, 600).unwrap();
        assert_eq!(
            sys.authenticate_session(&old_id, old_cred.expose_for_transport(), Role::Observer)
                .unwrap_err(),
            IdentityError::SessionRevoked
        );
        assert_eq!(
            sys.issue_receipt(
                &old_identity,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap_err(),
            IdentityError::SessionRevoked
        );
    }

    #[test]
    fn independence_is_about_principals_not_sessions() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (_, _, op_identity) =
            session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let (_, _, ob_identity) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        assert!(sys
            .principals_are_independent(&op_identity, &ob_identity)
            .unwrap());
        // The same principal holding two live sessions (one per role) is
        // still one principal: independence is about principals.
        let dual = sys
            .authenticate_principal("dual-1", b"dual-secret")
            .unwrap();
        let (d_id1, d_cred1) = sys.issue_session(&dual, Role::Operator, 600).unwrap();
        let dual_op = sys
            .authenticate_session(&d_id1, d_cred1.expose_for_transport(), Role::Operator)
            .unwrap();
        let (d_id2, d_cred2) = sys.issue_session(&dual, Role::Observer, 600).unwrap();
        let dual_ob = sys
            .authenticate_session(&d_id2, d_cred2.expose_for_transport(), Role::Observer)
            .unwrap();
        assert!(!sys.principals_are_independent(&dual_op, &dual_ob).unwrap());
    }

    #[test]
    fn serial_exhaustion_fails_closed() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        sys.next_serial = u64::MAX;
        assert_eq!(
            sys.authenticate_principal("operator-1", b"operator-secret")
                .unwrap_err(),
            IdentityError::SerialExhausted
        );
    }

    #[test]
    fn entropy_failure_issues_nothing() {
        let clock = ManualClock::at(1_000);
        let mut sys = AuthoritySystem::internal_new(
            Box::new(FailingEntropy),
            Box::new(clock),
            policy(),
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let principal = sys
            .authenticate_principal("operator-1", b"operator-secret")
            .unwrap();
        assert_eq!(
            sys.issue_session(&principal, Role::Operator, 600)
                .unwrap_err(),
            IdentityError::EntropyUnavailable
        );
        assert!(sys.sessions.is_empty());
    }

    #[test]
    fn empty_binding_identifiers_are_rejected() {
        assert_eq!(
            ReceiptBinding::new(
                "",
                Digest::of_bytes(&[7u8; 32]),
                "act",
                Digest::of_bytes(&[9u8; 32])
            )
            .unwrap_err(),
            IdentityError::InvalidBinding
        );
        assert_eq!(
            ReceiptBinding::new(
                "run-1",
                Digest::of_bytes(&[7u8; 32]),
                "  ",
                Digest::of_bytes(&[9u8; 32])
            )
            .unwrap_err(),
            IdentityError::InvalidBinding
        );
    }

    #[test]
    fn session_capacity_is_enforced() {
        let clock = ManualClock::at(1_000);
        let mut small = policy();
        small.max_sessions = 1;
        let mut sys = AuthoritySystem::internal_new(
            Box::new(CounterEntropy(0)),
            Box::new(clock),
            small,
            [42u8; AUTHORITY_ID_BYTES],
            enrollments(),
        );
        let _ = session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let observer = sys
            .authenticate_principal("observer-1", b"observer-secret")
            .unwrap();
        assert_eq!(
            sys.issue_session(&observer, Role::Observer, 600)
                .unwrap_err(),
            IdentityError::CapacityExceeded
        );
    }

    #[test]
    fn invented_session_credential_is_rejected() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (id, _cred, _) =
            session_for(&mut sys, "operator-1", b"operator-secret", Role::Operator);
        let invented = [0xABu8; SESSION_CREDENTIAL_BYTES];
        assert_eq!(
            sys.authenticate_session(&id, &invented, Role::Operator)
                .unwrap_err(),
            IdentityError::UnknownCredential
        );
    }

    #[test]
    fn cross_run_receipt_substitution_is_rejected() {
        let clock = ManualClock::at(1_000);
        let mut sys = system(clock);
        let (_, _, observer) =
            session_for(&mut sys, "observer-1", b"observer-secret", Role::Observer);
        let receipt = sys
            .issue_receipt(
                &observer,
                ReceiptDomain::OutcomeVerification,
                binding("run-1"),
                300,
            )
            .unwrap();
        assert_eq!(
            sys.validate_receipt(
                &receipt,
                ReceiptDomain::OutcomeVerification,
                &binding("run-2")
            )
            .unwrap_err(),
            IdentityError::ReceiptBindingMismatch
        );
    }
}
