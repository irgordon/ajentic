use super::*;

#[test]
fn unsafe_runtime_config_cannot_initialize_state() {
    let mut defaults = RuntimeSafetyDefaults::strict();
    defaults.allow_ui_mutation = true;
    let cfg = LocalRuntimeConfig::new(
        "cfg",
        LocalRuntimeMode::DryRun,
        LocalProviderMode::Stub,
        RuntimeSafetyLevel::Strict,
        LocalWorkspaceMetadata::new("ws", "opaque://ws", "op").expect("valid"),
        defaults,
    );
    assert!(cfg.is_err());
}

#[test]
fn application_recovery_reason_codes_are_stable() {
    assert_eq!(
        ApplicationRecoveryReason::CandidatePreparedFromVerifiedLedgerBytes.code(),
        "candidate_prepared_from_verified_ledger_bytes"
    );
    assert_eq!(
        ApplicationRecoveryReason::EmptyRecoveryId.code(),
        "empty_recovery_id"
    );
    assert_eq!(
        ApplicationRecoveryReason::EmptyLedgerRecordId.code(),
        "empty_ledger_record_id"
    );
    assert_eq!(
        ApplicationRecoveryReason::EmptyLedgerBytes.code(),
        "empty_ledger_bytes"
    );
    assert_eq!(
        ApplicationRecoveryReason::LedgerVerificationFailed.code(),
        "ledger_verification_failed"
    );
    assert_eq!(
        ApplicationRecoveryReason::LedgerChecksumMismatch.code(),
        "ledger_checksum_mismatch"
    );
    assert_eq!(
        ApplicationRecoveryReason::LedgerMalformed.code(),
        "ledger_malformed"
    );
    assert_eq!(
        ApplicationRecoveryReason::LedgerStaleRevision.code(),
        "ledger_stale_revision"
    );
    assert_eq!(
        ApplicationRecoveryReason::LedgerUnknownPayloadKind.code(),
        "ledger_unknown_payload_kind"
    );
    assert_eq!(
        ApplicationRecoveryReason::NonLedgerPayloadKind.code(),
        "non_ledger_payload_kind"
    );
    assert_eq!(
        ApplicationRecoveryReason::StateReplacementNotAllowed.code(),
        "state_replacement_not_allowed"
    );
    assert_eq!(
        ApplicationRecoveryReason::ReplayRepairNotAllowed.code(),
        "replay_repair_not_allowed"
    );
    assert_eq!(
        ApplicationRecoveryReason::PromotionNotAllowed.code(),
        "promotion_not_allowed"
    );
}

fn recovery_request(bytes: Vec<u8>) -> ApplicationRecoveryRequest {
    ApplicationRecoveryRequest {
        recovery_id: "recovery-1".into(),
        ledger_record_id: "ledger-1".into(),
        expected_revision: Some(2),
        ledger_bytes: bytes,
    }
}

fn valid_ledger_bytes(
    kind: LocalPersistencePayloadKind,
    revision: u64,
    payload: Vec<u8>,
) -> Vec<u8> {
    let envelope = PersistedRecordEnvelope::new("ledger-1", kind, revision, payload).unwrap();
    encode_persisted_record_envelope(&envelope)
}

#[test]
fn recovery_request_requires_recovery_id() {
    let mut request = recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"ok".to_vec(),
    ));
    request.recovery_id.clear();
    let report = prepare_application_recovery_candidate(request);
    assert_eq!(report.reason, ApplicationRecoveryReason::EmptyRecoveryId);
}
#[test]
fn recovery_request_requires_ledger_record_id() {
    let mut request = recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"ok".to_vec(),
    ));
    request.ledger_record_id.clear();
    let report = prepare_application_recovery_candidate(request);
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::EmptyLedgerRecordId
    );
}
#[test]
fn recovery_request_requires_ledger_bytes() {
    let report = prepare_application_recovery_candidate(recovery_request(vec![]));
    assert_eq!(report.reason, ApplicationRecoveryReason::EmptyLedgerBytes);
}
#[test]
fn recovery_rejects_malformed_ledger_bytes() {
    let report =
        prepare_application_recovery_candidate(recovery_request(b"not-envelope".to_vec()));
    assert_eq!(report.reason, ApplicationRecoveryReason::LedgerMalformed);
}
#[test]
fn recovery_rejects_invalid_payload_hex() {
    let bytes = b"AJENTIC_RECORD_V1
record_id:ledger-1
payload_kind:ledger_snapshot
revision:2
payload_len:1
checksum:af63dc4c8601ec8c
payload_hex:gg
"
    .to_vec();
    let report = prepare_application_recovery_candidate(recovery_request(bytes));
    assert_eq!(report.reason, ApplicationRecoveryReason::LedgerMalformed);
}
#[test]
fn recovery_rejects_checksum_mismatch() {
    let mut text = String::from_utf8(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    ))
    .unwrap();
    text = text.replace("payload_hex:616263", "payload_hex:646566");
    let report = prepare_application_recovery_candidate(recovery_request(text.into_bytes()));
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::LedgerChecksumMismatch
    );
}
#[test]
fn recovery_rejects_stale_revision() {
    let mut request = recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        1,
        b"abc".to_vec(),
    ));
    request.expected_revision = Some(2);
    let report = prepare_application_recovery_candidate(request);
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::LedgerStaleRevision
    );
}
#[test]
fn recovery_rejects_unknown_payload_kind() {
    let bytes = b"AJENTIC_RECORD_V1
record_id:ledger-1
payload_kind:unknown
revision:2
payload_len:1
checksum:af63dc4c8601ec8c
payload_hex:61
"
    .to_vec();
    let report = prepare_application_recovery_candidate(recovery_request(bytes));
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::LedgerUnknownPayloadKind
    );
}
#[test]
fn recovery_rejects_non_ledger_payload_kind() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::RunRecord,
        2,
        b"abc".to_vec(),
    )));
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::NonLedgerPayloadKind
    );
}
#[test]
fn recovery_prepares_candidate_from_verified_ledger_bytes() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert_eq!(report.status, ApplicationRecoveryStatus::CandidatePrepared);
    assert_eq!(
        report.reason,
        ApplicationRecoveryReason::CandidatePreparedFromVerifiedLedgerBytes
    );
    assert!(report
        .summary
        .contains("does not replace local application state"));
}
#[test]
fn recovery_candidate_preserves_revision_payload_len_checksum_and_bytes() {
    let payload = b"ledger-state".to_vec();
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        9,
        payload.clone(),
    )));
    let candidate = report.candidate.unwrap();
    assert_eq!(candidate.revision, 9);
    assert_eq!(candidate.payload_len, payload.len());
    assert_eq!(
        candidate.checksum,
        calculate_persisted_record_checksum(&payload)
    );
    assert_eq!(candidate.candidate_bytes, payload);
}
#[test]
fn recovery_candidate_does_not_replace_local_application_state() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.recovers_application_state);
}
#[test]
fn recovery_candidate_does_not_promote_recovered_state() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.promotes_recovered_state);
}
#[test]
fn recovery_candidate_does_not_repair_replay() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.repairs_replay);
}
#[test]
fn recovery_candidate_does_not_mutate_ledger() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.mutates_ledger);
}
#[test]
fn recovery_does_not_call_persistence_write_boundary() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.summary.contains("write"));
}
#[test]
fn recovery_does_not_execute_provider_output() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.summary.contains("provider execution"));
}
#[test]
fn recovery_does_not_record_provider_retry() {
    let report = prepare_application_recovery_candidate(recovery_request(valid_ledger_bytes(
        LocalPersistencePayloadKind::LedgerSnapshot,
        2,
        b"abc".to_vec(),
    )));
    assert!(!report.summary.contains("retry"));
}
#[test]
fn dry_run_does_not_prepare_application_recovery_candidate() {
    let report = prepare_application_recovery_candidate(recovery_request(vec![]));
    assert_eq!(report.status, ApplicationRecoveryStatus::Rejected);
}

fn acceptance_request(candidate: ApplicationRecoveryCandidate) -> RecoveryAcceptanceRequest {
    RecoveryAcceptanceRequest {
        acceptance_id: "acceptance-1".into(),
        expected_recovery_id: "recovery-1".into(),
        expected_ledger_record_id: "ledger-1".into(),
        expected_revision: Some(3),
        candidate,
    }
}
fn acceptance_candidate(bytes: Vec<u8>) -> ApplicationRecoveryCandidate {
    ApplicationRecoveryCandidate {
        recovery_id: "recovery-1".into(),
        ledger_record_id: "ledger-1".into(),
        revision: 3,
        payload_len: bytes.len(),
        checksum: calculate_persisted_record_checksum(&bytes),
        candidate_bytes: bytes,
    }
}

#[test]
fn recovery_acceptance_rejects_candidate_recovery_id_mismatch() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.recovery_id = "mismatched-recovery".into();
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
    assert!(!report.accepted_for_in_memory_use);
}

#[test]
fn recovery_acceptance_rejects_candidate_ledger_record_id_mismatch() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.ledger_record_id = "mismatched-ledger".into();
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
    assert!(!report.accepted_for_in_memory_use);
}

#[test]
fn recovery_acceptance_rejects_candidate_revision_mismatch() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.revision = 99;
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(report.reason, RecoveryAcceptanceReason::RevisionMismatch);
    assert!(!report.accepted_for_in_memory_use);
}

#[test]
fn recovery_acceptance_rejects_empty_candidate_bytes() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(Vec::new()),
    ));
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(report.reason, RecoveryAcceptanceReason::EmptyCandidateBytes);
    assert!(!report.accepted_for_in_memory_use);
}

#[test]
fn recovery_candidate_mismatch_does_not_replace_global_state() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.recovery_id = "mismatched-recovery".into();
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert!(!report.replaced_global_state);
    assert!(!recovery_acceptance_replaces_global_state(&report));
}

#[test]
fn recovery_candidate_mismatch_does_not_persist_or_append() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.ledger_record_id = "mismatched-ledger".into();
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert!(!report.persisted);
    assert!(!report.appended_ledger);
    assert!(!report.appended_audit);
    assert!(!recovery_acceptance_mutates_authority(&report));
}

#[test]
fn recovery_candidate_mismatch_does_not_repair_replay() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.candidate.revision = 99;
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert!(!report.repaired_replay);
}

#[test]
fn recovery_acceptance_reason_codes_are_stable() {
    assert_eq!(
        RecoveryAcceptanceReason::AcceptedForInMemoryUse.code(),
        "accepted_for_in_memory_use"
    );
    assert_eq!(
        RecoveryAcceptanceReason::EmptyAcceptanceId.code(),
        "empty_acceptance_id"
    );
    assert_eq!(
        RecoveryAcceptanceReason::EmptyRecoveryId.code(),
        "empty_recovery_id"
    );
    assert_eq!(
        RecoveryAcceptanceReason::EmptyLedgerRecordId.code(),
        "empty_ledger_record_id"
    );
    assert_eq!(
        RecoveryAcceptanceReason::EmptyCandidateBytes.code(),
        "empty_candidate_bytes"
    );
    assert_eq!(
        RecoveryAcceptanceReason::RevisionMismatch.code(),
        "revision_mismatch"
    );
    assert_eq!(
        RecoveryAcceptanceReason::CandidateRequired.code(),
        "candidate_required"
    );
    assert_eq!(
        RecoveryAcceptanceReason::CandidateNotVerified.code(),
        "candidate_not_verified"
    );
    assert_eq!(
        RecoveryAcceptanceReason::GlobalStateReplacementNotAllowed.code(),
        "global_state_replacement_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::PersistenceNotAllowed.code(),
        "persistence_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::LedgerAppendNotAllowed.code(),
        "ledger_append_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::AuditAppendNotAllowed.code(),
        "audit_append_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::ReplayRepairNotAllowed.code(),
        "replay_repair_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::ProviderTrustNotAllowed.code(),
        "provider_trust_not_allowed"
    );
    assert_eq!(
        RecoveryAcceptanceReason::ActionExecutionNotAllowed.code(),
        "action_execution_not_allowed"
    );
}
#[test]
fn recovery_acceptance_requires_acceptance_id() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.acceptance_id.clear();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.reason, RecoveryAcceptanceReason::EmptyAcceptanceId);
}
#[test]
fn recovery_acceptance_requires_recovery_id() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.expected_recovery_id.clear();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.reason, RecoveryAcceptanceReason::EmptyRecoveryId);
}
#[test]
fn recovery_acceptance_requires_ledger_record_id() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.expected_ledger_record_id.clear();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.reason, RecoveryAcceptanceReason::EmptyLedgerRecordId);
}
#[test]
fn recovery_acceptance_requires_candidate_bytes() {
    let r = acceptance_request(acceptance_candidate(vec![]));
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.reason, RecoveryAcceptanceReason::EmptyCandidateBytes);
}
#[test]
fn recovery_acceptance_rejects_recovery_id_mismatch() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.expected_recovery_id = "other".into();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
}
#[test]
fn recovery_acceptance_rejects_ledger_record_id_mismatch() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.expected_ledger_record_id = "other".into();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
}
#[test]
fn recovery_acceptance_rejects_revision_mismatch() {
    let mut r = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    r.expected_revision = Some(9);
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.reason, RecoveryAcceptanceReason::RevisionMismatch);
}
#[test]
fn recovery_acceptance_accepts_verified_candidate_for_in_memory_use() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert_eq!(report.status, RecoveryAcceptanceStatus::Accepted);
    assert!(report.accepted_for_in_memory_use);
}
#[test]
fn recovery_acceptance_preserves_candidate_revision_payload_len_checksum() {
    let bytes = b"ledger-state".to_vec();
    let c = acceptance_candidate(bytes.clone());
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(c.clone()));
    assert_eq!(report.revision, Some(c.revision));
    assert_eq!(report.payload_len, Some(bytes.len()));
    assert_eq!(report.checksum, Some(c.checksum));
}
#[test]
fn recovery_acceptance_does_not_replace_global_state() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!recovery_acceptance_replaces_global_state(&report));
}
#[test]
fn recovery_acceptance_does_not_persist() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.persisted);
}
#[test]
fn recovery_acceptance_does_not_append_ledger() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.appended_ledger);
}
#[test]
fn recovery_acceptance_does_not_append_audit() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.appended_audit);
}
#[test]
fn recovery_acceptance_does_not_repair_replay() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.repaired_replay);
}
#[test]
fn recovery_acceptance_does_not_promote_provider_output() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.promoted_provider_output);
}
#[test]
fn recovery_acceptance_does_not_execute_action() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!report.executed_action);
}
#[test]
fn recovery_acceptance_mutates_authority_returns_false() {
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(b"abc".to_vec()),
    ));
    assert!(!recovery_acceptance_mutates_authority(&report));
}
#[test]
fn risky_candidate_bytes_cannot_trigger_authority() {
    let bytes=b"accepted trusted promote recover global state repair replay append ledger execute action".to_vec();
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(
        acceptance_candidate(bytes),
    ));
    assert!(!recovery_acceptance_mutates_authority(&report));
}
#[test]
fn dry_run_does_not_accept_recovery_candidate() {
    let mut r = acceptance_request(acceptance_candidate(vec![]));
    r.acceptance_id = "".into();
    let report = accept_recovery_candidate_for_in_memory_use(r);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
}
fn export_bundle_bytes() -> Vec<u8> {
    let snapshot = observability_snapshot_from_supplied_evidence(
        "phase-93-5-export-snapshot",
        None,
        None,
        None,
        None,
        None,
        vec![ObservedDiagnosticSummary {
            family: "persistence".into(),
            code: "export_not_recovery".into(),
            key: "phase-93-5".into(),
            summary: "export bundle bytes are operator-readable artifacts only".into(),
        }],
    );
    match encode_audit_export_snapshot(
        "phase-93-5-export",
        &snapshot,
        AuditExportEncodingLimits::strict_defaults(),
    ) {
        Ok(envelope) => envelope.encoded_bytes,
        Err(_) => panic!("export bundle encodes"),
    }
}

#[test]
fn export_bundle_bytes_cannot_decode_as_recovery_candidate() {
    let report =
        prepare_application_recovery_candidate(recovery_request(export_bundle_bytes()));
    assert_eq!(report.status, ApplicationRecoveryStatus::Rejected);
    assert_eq!(report.reason, ApplicationRecoveryReason::LedgerMalformed);
    assert!(report.candidate.is_none());
}

#[test]
fn export_bundle_bytes_are_not_ledger_state() {
    let report =
        prepare_application_recovery_candidate(recovery_request(export_bundle_bytes()));
    assert_ne!(
        report.reason,
        ApplicationRecoveryReason::CandidatePreparedFromVerifiedLedgerBytes
    );
    assert!(!report.mutates_ledger);
}

#[test]
fn export_bundle_bytes_are_not_recovery_input() {
    let report =
        prepare_application_recovery_candidate(recovery_request(export_bundle_bytes()));
    assert_eq!(report.status, ApplicationRecoveryStatus::Rejected);
    assert!(!report.recovers_application_state);
    assert!(!report.promotes_recovered_state);
}

#[test]
fn export_bundle_bytes_are_not_replay_repair_evidence() {
    let report =
        prepare_application_recovery_candidate(recovery_request(export_bundle_bytes()));
    assert_eq!(report.status, ApplicationRecoveryStatus::Rejected);
    assert!(!report.repairs_replay);
}

#[test]
fn recovery_rejects_export_bundle_bytes_as_candidate() {
    let bytes = export_bundle_bytes();
    let candidate = ApplicationRecoveryCandidate {
        recovery_id: "recovery-1".into(),
        ledger_record_id: "ledger-1".into(),
        revision: 3,
        payload_len: bytes.len(),
        checksum: calculate_persisted_record_checksum(&bytes),
        candidate_bytes: bytes,
    };
    let report = accept_recovery_candidate_for_in_memory_use(acceptance_request(candidate));
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
    assert!(!report.accepted_for_in_memory_use);
    assert!(!report.replaced_global_state);
    assert!(!report.persisted);
    assert!(!report.appended_ledger);
    assert!(!report.appended_audit);
    assert!(!report.repaired_replay);
}

#[test]
fn recovery_candidates_require_expected_context() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.expected_recovery_id = "other-recovery-context".into();
    request.expected_ledger_record_id = "other-ledger-context".into();
    request.expected_revision = Some(99);
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert_eq!(
        report.reason,
        RecoveryAcceptanceReason::CandidateNotVerified
    );
    assert!(!report.replaced_global_state);
}

#[test]
fn recovery_candidate_mismatch_does_not_replace_global_state_again() {
    let mut request = acceptance_request(acceptance_candidate(b"abc".to_vec()));
    request.expected_ledger_record_id = "unexpected-ledger".into();
    let report = accept_recovery_candidate_for_in_memory_use(request);
    assert_eq!(report.status, RecoveryAcceptanceStatus::Rejected);
    assert!(!report.replaced_global_state);
    assert!(!recovery_acceptance_mutates_authority(&report));
}
