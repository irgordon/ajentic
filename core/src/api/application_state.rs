use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationStateError {
    EmptyStateId,
    EmptyProjectionId,
    EmptyRunId,
    EmptyContextPacketId,
    EmptyMemorySnapshotId,
    UnsafeRuntimeConfig,
    ProjectionFailed,
}

impl ApplicationStateError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyStateId => "empty_state_id",
            Self::EmptyProjectionId => "empty_projection_id",
            Self::EmptyRunId => "empty_run_id",
            Self::EmptyContextPacketId => "empty_context_packet_id",
            Self::EmptyMemorySnapshotId => "empty_memory_snapshot_id",
            Self::UnsafeRuntimeConfig => "unsafe_runtime_config",
            Self::ProjectionFailed => "projection_failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationContextMetadata {
    pub packet_id: String,
    pub slice_count: usize,
    pub source_count: usize,
    pub budget_used: usize,
    pub budget_max: usize,
}

impl ApplicationContextMetadata {
    pub fn new(
        packet_id: impl Into<String>,
        slice_count: usize,
        source_count: usize,
        budget_used: usize,
        budget_max: usize,
    ) -> Result<Self, ApplicationStateError> {
        let packet_id = packet_id.into();
        if packet_id.is_empty() {
            return Err(ApplicationStateError::EmptyContextPacketId);
        }
        Ok(Self {
            packet_id,
            slice_count,
            source_count,
            budget_used,
            budget_max,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationMemoryMetadata {
    pub snapshot_id: String,
    pub active_entries: usize,
    pub disabled_entries: usize,
    pub rejected_entries: usize,
}

impl ApplicationMemoryMetadata {
    pub fn new(
        snapshot_id: impl Into<String>,
        active_entries: usize,
        disabled_entries: usize,
        rejected_entries: usize,
    ) -> Result<Self, ApplicationStateError> {
        let snapshot_id = snapshot_id.into();
        if snapshot_id.is_empty() {
            return Err(ApplicationStateError::EmptyMemorySnapshotId);
        }
        Ok(Self {
            snapshot_id,
            active_entries,
            disabled_entries,
            rejected_entries,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalApplicationState {
    pub state_id: String,
    pub projection_id: String,
    pub run_id: String,
    pub runtime_config: LocalRuntimeConfig,
    pub harness_state: crate::state::HarnessState,
    pub controlled_run: crate::execution::ControlledRunResult,
    pub provider_output: crate::execution::ProviderOutput,
    pub integration_output: IntegrationOutput,
    pub ledger: crate::ledger::Ledger,
    pub replay_report: crate::replay::ReplayReport,
    pub audit_projections: Vec<crate::audit::AuditProjection>,
    pub context: ApplicationContextMetadata,
    pub memory: ApplicationMemoryMetadata,
}

impl LocalApplicationState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        state_id: impl Into<String>,
        projection_id: impl Into<String>,
        run_id: impl Into<String>,
        runtime_config: LocalRuntimeConfig,
        harness_state: crate::state::HarnessState,
        controlled_run: crate::execution::ControlledRunResult,
        provider_output: crate::execution::ProviderOutput,
        integration_output: IntegrationOutput,
        ledger: crate::ledger::Ledger,
        replay_report: crate::replay::ReplayReport,
        audit_projections: Vec<crate::audit::AuditProjection>,
        context: ApplicationContextMetadata,
        memory: ApplicationMemoryMetadata,
    ) -> Result<Self, ApplicationStateError> {
        let state_id = state_id.into();
        if state_id.is_empty() {
            return Err(ApplicationStateError::EmptyStateId);
        }
        let projection_id = projection_id.into();
        if projection_id.is_empty() {
            return Err(ApplicationStateError::EmptyProjectionId);
        }
        let run_id = run_id.into();
        if run_id.is_empty() {
            return Err(ApplicationStateError::EmptyRunId);
        }
        if local_runtime_config_allows_authority_bypass(&runtime_config) {
            return Err(ApplicationStateError::UnsafeRuntimeConfig);
        }
        Ok(Self {
            state_id,
            projection_id,
            run_id,
            runtime_config,
            harness_state,
            controlled_run,
            provider_output,
            integration_output,
            ledger,
            replay_report,
            audit_projections,
            context,
            memory,
        })
    }

    pub fn state_id(&self) -> &str {
        &self.state_id
    }
    pub fn run_id(&self) -> &str {
        &self.run_id
    }
    pub fn ledger_event_count(&self) -> usize {
        self.ledger.events().len()
    }
    pub fn last_ledger_revision(&self) -> Option<u64> {
        self.ledger.last_revision()
    }

    pub fn derive_read_projection(
        &self,
    ) -> Result<ApplicationReadProjection, ApplicationStateError> {
        ApplicationReadProjection::new(
            self.projection_id.clone(),
            self.run_id.clone(),
            &self.runtime_config,
            &self.harness_state,
            &self.controlled_run,
            &self.provider_output,
            &self.integration_output,
            &self.ledger,
            &self.replay_report,
            &self.audit_projections,
            self.context.packet_id.clone(),
            self.context.slice_count,
            self.context.source_count,
            self.context.budget_used,
            self.context.budget_max,
            self.memory.snapshot_id.clone(),
            self.memory.active_entries,
            self.memory.disabled_entries,
            self.memory.rejected_entries,
        )
        .map_err(|error| match error {
            ReadProjectionError::UnsafeRuntimeConfig => ApplicationStateError::UnsafeRuntimeConfig,
            _ => ApplicationStateError::ProjectionFailed,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationRecoveryStatus {
    CandidatePrepared,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationRecoveryReason {
    CandidatePreparedFromVerifiedLedgerBytes,
    EmptyRecoveryId,
    EmptyLedgerRecordId,
    EmptyLedgerBytes,
    LedgerVerificationFailed,
    LedgerChecksumMismatch,
    LedgerMalformed,
    LedgerStaleRevision,
    LedgerUnknownPayloadKind,
    NonLedgerPayloadKind,
    StateReplacementNotAllowed,
    ReplayRepairNotAllowed,
    PromotionNotAllowed,
}

impl ApplicationRecoveryReason {
    pub fn code(&self) -> &'static str {
        match self {
            Self::CandidatePreparedFromVerifiedLedgerBytes => {
                "candidate_prepared_from_verified_ledger_bytes"
            }
            Self::EmptyRecoveryId => "empty_recovery_id",
            Self::EmptyLedgerRecordId => "empty_ledger_record_id",
            Self::EmptyLedgerBytes => "empty_ledger_bytes",
            Self::LedgerVerificationFailed => "ledger_verification_failed",
            Self::LedgerChecksumMismatch => "ledger_checksum_mismatch",
            Self::LedgerMalformed => "ledger_malformed",
            Self::LedgerStaleRevision => "ledger_stale_revision",
            Self::LedgerUnknownPayloadKind => "ledger_unknown_payload_kind",
            Self::NonLedgerPayloadKind => "non_ledger_payload_kind",
            Self::StateReplacementNotAllowed => "state_replacement_not_allowed",
            Self::ReplayRepairNotAllowed => "replay_repair_not_allowed",
            Self::PromotionNotAllowed => "promotion_not_allowed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationRecoveryRequest {
    pub recovery_id: String,
    pub ledger_record_id: String,
    pub expected_revision: Option<u64>,
    pub ledger_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationRecoveryCandidate {
    pub recovery_id: String,
    pub ledger_record_id: String,
    pub revision: u64,
    pub payload_len: usize,
    pub checksum: String,
    pub candidate_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationRecoveryReport {
    pub status: ApplicationRecoveryStatus,
    pub reason: ApplicationRecoveryReason,
    pub recovery_id: String,
    pub ledger_record_id: String,
    pub revision: Option<u64>,
    pub payload_len: Option<usize>,
    pub checksum: Option<String>,
    pub candidate: Option<ApplicationRecoveryCandidate>,
    pub recovers_application_state: bool,
    pub promotes_recovered_state: bool,
    pub repairs_replay: bool,
    pub mutates_ledger: bool,
    pub summary: String,
}

pub fn prepare_application_recovery_candidate(
    request: ApplicationRecoveryRequest,
) -> ApplicationRecoveryReport {
    let mut report = ApplicationRecoveryReport {
        status: ApplicationRecoveryStatus::Rejected,
        reason: ApplicationRecoveryReason::LedgerVerificationFailed,
        recovery_id: request.recovery_id.clone(),
        ledger_record_id: request.ledger_record_id.clone(),
        revision: None,
        payload_len: None,
        checksum: None,
        candidate: None,
        recovers_application_state: false,
        promotes_recovered_state: false,
        repairs_replay: false,
        mutates_ledger: false,
        summary: "recovery candidate rejected; verified ledger bytes are required and do not replace local application state".to_string(),
    };

    if request.recovery_id.is_empty() {
        report.reason = ApplicationRecoveryReason::EmptyRecoveryId;
        return report;
    }
    if request.ledger_record_id.is_empty() {
        report.reason = ApplicationRecoveryReason::EmptyLedgerRecordId;
        return report;
    }
    if request.ledger_bytes.is_empty() {
        report.reason = ApplicationRecoveryReason::EmptyLedgerBytes;
        return report;
    }

    let envelope = match decode_persisted_record_envelope(&request.ledger_bytes) {
        Ok(envelope) => envelope,
        Err(error) => {
            report.reason = match error {
                PersistedRecordEnvelopeError::ChecksumMismatch => {
                    ApplicationRecoveryReason::LedgerChecksumMismatch
                }
                PersistedRecordEnvelopeError::UnknownPayloadKind => {
                    ApplicationRecoveryReason::LedgerUnknownPayloadKind
                }
                PersistedRecordEnvelopeError::PayloadLengthMismatch
                | PersistedRecordEnvelopeError::InvalidPayloadHex
                | PersistedRecordEnvelopeError::MalformedRecord => {
                    ApplicationRecoveryReason::LedgerMalformed
                }
                _ => ApplicationRecoveryReason::LedgerVerificationFailed,
            };
            return report;
        }
    };

    if envelope.payload_kind != LocalPersistencePayloadKind::LedgerSnapshot {
        report.reason = ApplicationRecoveryReason::NonLedgerPayloadKind;
        return report;
    }

    let verification = verify_persisted_record_envelope(&envelope, request.expected_revision);
    if verification.status != PersistedRecordVerificationStatus::Valid {
        report.reason = match verification.status {
            PersistedRecordVerificationStatus::ChecksumMismatch => {
                ApplicationRecoveryReason::LedgerChecksumMismatch
            }
            PersistedRecordVerificationStatus::UnknownPayloadKind => {
                ApplicationRecoveryReason::LedgerUnknownPayloadKind
            }
            PersistedRecordVerificationStatus::StaleRevision => {
                ApplicationRecoveryReason::LedgerStaleRevision
            }
            PersistedRecordVerificationStatus::PayloadLengthMismatch
            | PersistedRecordVerificationStatus::InvalidPayloadHex
            | PersistedRecordVerificationStatus::MalformedRecord => {
                ApplicationRecoveryReason::LedgerMalformed
            }
            _ => ApplicationRecoveryReason::LedgerVerificationFailed,
        };
        return report;
    }

    report.status = ApplicationRecoveryStatus::CandidatePrepared;
    report.reason = ApplicationRecoveryReason::CandidatePreparedFromVerifiedLedgerBytes;
    report.revision = Some(envelope.revision);
    report.payload_len = Some(envelope.payload_len);
    report.checksum = Some(envelope.checksum.clone());
    report.candidate = Some(ApplicationRecoveryCandidate {
        recovery_id: request.recovery_id,
        ledger_record_id: request.ledger_record_id,
        revision: envelope.revision,
        payload_len: envelope.payload_len,
        checksum: envelope.checksum,
        candidate_bytes: envelope.payload,
    });
    report.summary = "recovery candidate prepared from verified ledger bytes; candidate does not replace local application state".to_string();
    report
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAcceptanceStatus {
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAcceptanceReason {
    AcceptedForInMemoryUse,
    EmptyAcceptanceId,
    EmptyRecoveryId,
    EmptyLedgerRecordId,
    EmptyCandidateBytes,
    RevisionMismatch,
    CandidateRequired,
    CandidateNotVerified,
    GlobalStateReplacementNotAllowed,
    PersistenceNotAllowed,
    LedgerAppendNotAllowed,
    AuditAppendNotAllowed,
    ReplayRepairNotAllowed,
    ProviderTrustNotAllowed,
    ActionExecutionNotAllowed,
}

impl RecoveryAcceptanceReason {
    pub fn code(&self) -> &'static str {
        match self {
            Self::AcceptedForInMemoryUse => "accepted_for_in_memory_use",
            Self::EmptyAcceptanceId => "empty_acceptance_id",
            Self::EmptyRecoveryId => "empty_recovery_id",
            Self::EmptyLedgerRecordId => "empty_ledger_record_id",
            Self::EmptyCandidateBytes => "empty_candidate_bytes",
            Self::RevisionMismatch => "revision_mismatch",
            Self::CandidateRequired => "candidate_required",
            Self::CandidateNotVerified => "candidate_not_verified",
            Self::GlobalStateReplacementNotAllowed => "global_state_replacement_not_allowed",
            Self::PersistenceNotAllowed => "persistence_not_allowed",
            Self::LedgerAppendNotAllowed => "ledger_append_not_allowed",
            Self::AuditAppendNotAllowed => "audit_append_not_allowed",
            Self::ReplayRepairNotAllowed => "replay_repair_not_allowed",
            Self::ProviderTrustNotAllowed => "provider_trust_not_allowed",
            Self::ActionExecutionNotAllowed => "action_execution_not_allowed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryAcceptanceRequest {
    pub acceptance_id: String,
    pub expected_recovery_id: String,
    pub expected_ledger_record_id: String,
    pub expected_revision: Option<u64>,
    pub candidate: ApplicationRecoveryCandidate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryAcceptanceReport {
    pub status: RecoveryAcceptanceStatus,
    pub reason: RecoveryAcceptanceReason,
    pub acceptance_id: String,
    pub recovery_id: String,
    pub ledger_record_id: String,
    pub revision: Option<u64>,
    pub payload_len: Option<usize>,
    pub checksum: Option<String>,
    pub accepted_for_in_memory_use: bool,
    pub replaced_global_state: bool,
    pub persisted: bool,
    pub appended_ledger: bool,
    pub appended_audit: bool,
    pub repaired_replay: bool,
    pub promoted_provider_output: bool,
    pub executed_action: bool,
    pub summary: String,
}

pub fn accept_recovery_candidate_for_in_memory_use(
    request: RecoveryAcceptanceRequest,
) -> RecoveryAcceptanceReport {
    let mut report = RecoveryAcceptanceReport {
        status: RecoveryAcceptanceStatus::Rejected,
        reason: RecoveryAcceptanceReason::CandidateRequired,
        acceptance_id: request.acceptance_id.clone(),
        recovery_id: request.candidate.recovery_id.clone(),
        ledger_record_id: request.candidate.ledger_record_id.clone(),
        revision: Some(request.candidate.revision),
        payload_len: Some(request.candidate.payload_len),
        checksum: Some(request.candidate.checksum.clone()),
        accepted_for_in_memory_use: false,
        replaced_global_state: false,
        persisted: false,
        appended_ledger: false,
        appended_audit: false,
        repaired_replay: false,
        promoted_provider_output: false,
        executed_action: false,
        summary: "recovery acceptance rejected; acceptance must be explicit, in-memory only, and does not replace global application state".to_string(),
    };

    if request.acceptance_id.is_empty() {
        report.reason = RecoveryAcceptanceReason::EmptyAcceptanceId;
        return report;
    }
    if request.expected_recovery_id.is_empty() {
        report.reason = RecoveryAcceptanceReason::EmptyRecoveryId;
        return report;
    }
    if request.expected_ledger_record_id.is_empty() {
        report.reason = RecoveryAcceptanceReason::EmptyLedgerRecordId;
        return report;
    }
    if request.candidate.candidate_bytes.is_empty() {
        report.reason = RecoveryAcceptanceReason::EmptyCandidateBytes;
        return report;
    }
    if recovery_candidate_bytes_look_like_export_bundle(&request.candidate.candidate_bytes) {
        report.reason = RecoveryAcceptanceReason::CandidateNotVerified;
        return report;
    }
    if request.candidate.recovery_id != request.expected_recovery_id {
        report.reason = RecoveryAcceptanceReason::CandidateNotVerified;
        return report;
    }
    if request.candidate.ledger_record_id != request.expected_ledger_record_id {
        report.reason = RecoveryAcceptanceReason::CandidateNotVerified;
        return report;
    }
    if let Some(expected_revision) = request.expected_revision {
        if request.candidate.revision != expected_revision {
            report.reason = RecoveryAcceptanceReason::RevisionMismatch;
            return report;
        }
    }

    report.status = RecoveryAcceptanceStatus::Accepted;
    report.reason = RecoveryAcceptanceReason::AcceptedForInMemoryUse;
    report.accepted_for_in_memory_use = true;
    report.summary = "recovery acceptance is explicit, in-memory only, and does not replace global application state".to_string();
    report
}

fn recovery_candidate_bytes_look_like_export_bundle(bytes: &[u8]) -> bool {
    bytes.starts_with(
        b"format_version=audit-export-v1
record_kind=observability-snapshot
",
    )
}

pub fn recovery_acceptance_replaces_global_state(report: &RecoveryAcceptanceReport) -> bool {
    report.replaced_global_state
}

pub fn recovery_acceptance_mutates_authority(report: &RecoveryAcceptanceReport) -> bool {
    report.replaced_global_state
        || report.persisted
        || report.appended_ledger
        || report.appended_audit
        || report.repaired_replay
        || report.promoted_provider_output
        || report.executed_action
}

#[cfg(test)]
#[path = "application_state_tests.rs"]
mod tests;

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    #[test]
    fn application_state_error_diagnostic_preserves_code() {
        let error = ApplicationStateError::EmptyStateId;
        let diagnostic = crate::api::application_state_error_diagnostic(error);
        assert_eq!(diagnostic.code, error.code());
    }
}
