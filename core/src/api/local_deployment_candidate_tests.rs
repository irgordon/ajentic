use super::*;

fn valid_boundary() -> LocalDeploymentCandidateBoundary {
    LocalDeploymentCandidateBoundary {
        candidate_identifier: "phase-116-local-candidate".to_string(),
        candidate_mode: "local_only".to_string(),
        local_only: true,
        evidence_references: LocalDeploymentCandidateEvidenceReferences {
            phase_113_deployment_configuration_evidence:
                "docs/operations/deployment-configuration-contract-phase-113.md".to_string(),
            phase_114_policy_governance_evidence:
                "docs/operations/policy-governance-versioning-phase-114.md".to_string(),
            phase_115_security_audit_evidence:
                "docs/operations/security-threat-model-abuse-case-audit-phase-115.md"
                    .to_string(),
            storage_configuration_reference: "phase-113-storage-configuration".to_string(),
            recovery_handoff_reference: "phase-112-recovery-handoff".to_string(),
        },
        residual_risk_acknowledgement: LocalDeploymentCandidateResidualRiskAcknowledgement {
            acknowledged: true,
            acknowledgement_reference: "phase-115-residual-risks".to_string(),
            residual_risks_reviewed: vec!["local-only-testing-risk".to_string()],
        },
        manual_review_required: true,
        supported_local_validation_commands: vec!["./scripts/check.sh".to_string()],
        unsupported_public_production_release_declarations: vec![
            "no-public-release".to_string(),
            "no-production-deployment".to_string(),
        ],
        authority_denials: LocalDeploymentCandidateAuthorityDenialSnapshot::denied(),
        mutates_filesystem: false,
        mutates_permissions: false,
        opens_network_socket: false,
        starts_service: false,
        launches_process: false,
        public_availability_claimed: false,
        production_readiness_claimed: false,
    }
}

fn valid_payload() -> String {
    [
        "local_deployment_candidate",
        "candidate_identifier=phase-116-local-candidate",
        "candidate_mode=local_only",
        "local_only=true",
        "phase_113_deployment_configuration_evidence=docs/operations/deployment-configuration-contract-phase-113.md",
        "phase_114_policy_governance_evidence=docs/operations/policy-governance-versioning-phase-114.md",
        "phase_115_security_audit_evidence=docs/operations/security-threat-model-abuse-case-audit-phase-115.md",
        "storage_configuration_reference=phase-113-storage-configuration",
        "recovery_handoff_reference=phase-112-recovery-handoff",
        "residual_risk_acknowledged=true",
        "residual_risk_acknowledgement_reference=phase-115-residual-risks",
        "residual_risks_reviewed=local-only-testing-risk",
        "manual_review_required=true",
        "supported_local_validation_commands=./scripts/check.sh,cargo test --manifest-path core/Cargo.toml phase_116 --all-targets",
        "unsupported_public_production_release_declarations=no-public-release,no-production-deployment,no-installer,no-update-channel,no-signing,no-publishing",
        "deployment_automation_enabled=false",
        "release_artifact_created=false",
        "installer_enabled=false",
        "update_channel_enabled=false",
        "signing_enabled=false",
        "publishing_enabled=false",
        "github_release_created=false",
        "release_tag_created=false",
        "production_deployment_enabled=false",
        "public_release_enabled=false",
        "public_use_approved=false",
        "production_human_use_approved=false",
        "provider_trust_granted=false",
        "provider_output_promoted=false",
        "replay_repaired=false",
        "recovery_promoted=false",
        "action_executed=false",
        "readiness_approved=false",
        "production_candidate_approved=false",
        "release_candidate_approved=false",
        "mutates_filesystem=false",
        "mutates_permissions=false",
        "opens_network_socket=false",
        "starts_service=false",
        "launches_process=false",
        "public_availability_claimed=false",
        "production_readiness_claimed=false",
    ]
    .join("\n")
}

#[test]
fn phase_116_valid_local_deployment_candidate_validates_as_local_only_contract_evidence() {
    let report = validate_local_deployment_candidate_boundary(&valid_boundary());
    assert_eq!(
        report.status,
        LocalDeploymentCandidateValidationStatus::Accepted
    );
    assert!(report.local_only);
    assert!(report.candidate_evidence_only);
    assert!(report.non_authoritative);
    assert!(report.manual_review_required);
    assert!(!local_deployment_candidate_grants_authority(&report));
    assert_eq!(
        report.reasons,
        vec![LocalDeploymentCandidateReason::LocalOnlyContractEvidenceAccepted]
    );
}

#[test]
fn phase_116_required_identity_evidence_risk_and_review_fields_reject() {
    let mut boundary = valid_boundary();
    boundary.candidate_identifier.clear();
    assert!(validate_local_deployment_candidate_boundary(&boundary)
        .reasons
        .contains(&LocalDeploymentCandidateReason::MissingCandidateIdentifier));

    let mut boundary = valid_boundary();
    boundary.candidate_mode.clear();
    boundary.local_only = false;
    let report = validate_local_deployment_candidate_boundary(&boundary);
    assert!(report
        .reasons
        .contains(&LocalDeploymentCandidateReason::MissingLocalOnlyMode));
    assert!(report
        .reasons
        .contains(&LocalDeploymentCandidateReason::NonLocalCandidateModeRejected));

    let mut boundary = valid_boundary();
    boundary
        .evidence_references
        .phase_113_deployment_configuration_evidence
        .clear();
    assert!(validate_local_deployment_candidate_boundary(&boundary).reasons.contains(
        &LocalDeploymentCandidateReason::MissingPhase113DeploymentConfigurationEvidenceReference
    ));

    let mut boundary = valid_boundary();
    boundary
        .evidence_references
        .phase_114_policy_governance_evidence
        .clear();
    assert!(validate_local_deployment_candidate_boundary(&boundary)
        .reasons
        .contains(
            &LocalDeploymentCandidateReason::MissingPhase114PolicyGovernanceEvidenceReference
        ));

    let mut boundary = valid_boundary();
    boundary
        .evidence_references
        .phase_115_security_audit_evidence
        .clear();
    assert!(validate_local_deployment_candidate_boundary(&boundary)
        .reasons
        .contains(
            &LocalDeploymentCandidateReason::MissingPhase115SecurityAuditEvidenceReference
        ));

    let mut boundary = valid_boundary();
    boundary.residual_risk_acknowledgement.acknowledged = false;
    assert!(validate_local_deployment_candidate_boundary(&boundary)
        .reasons
        .contains(&LocalDeploymentCandidateReason::MissingResidualRiskAcknowledgement));

    let mut boundary = valid_boundary();
    boundary.manual_review_required = false;
    assert!(validate_local_deployment_candidate_boundary(&boundary)
        .reasons
        .contains(&LocalDeploymentCandidateReason::MissingManualReviewPosture));
}

#[test]
fn phase_116_authority_and_release_claims_reject() {
    let cases: Vec<(&str, LocalDeploymentCandidateReason)> = vec![
        (
            "deployment_automation_enabled",
            LocalDeploymentCandidateReason::DeploymentAutomationRejected,
        ),
        (
            "release_artifact_created",
            LocalDeploymentCandidateReason::ReleaseArtifactCreationRejected,
        ),
        (
            "installer_enabled",
            LocalDeploymentCandidateReason::InstallerRejected,
        ),
        (
            "update_channel_enabled",
            LocalDeploymentCandidateReason::UpdateChannelRejected,
        ),
        (
            "signing_enabled",
            LocalDeploymentCandidateReason::SigningRejected,
        ),
        (
            "publishing_enabled",
            LocalDeploymentCandidateReason::PublishingRejected,
        ),
        (
            "github_release_created",
            LocalDeploymentCandidateReason::GithubReleaseRejected,
        ),
        (
            "release_tag_created",
            LocalDeploymentCandidateReason::ReleaseTagRejected,
        ),
        (
            "production_deployment_enabled",
            LocalDeploymentCandidateReason::ProductionDeploymentRejected,
        ),
        (
            "public_release_enabled",
            LocalDeploymentCandidateReason::PublicReleaseRejected,
        ),
        (
            "public_use_approved",
            LocalDeploymentCandidateReason::PublicUseApprovalRejected,
        ),
        (
            "production_human_use_approved",
            LocalDeploymentCandidateReason::ProductionHumanUseApprovalRejected,
        ),
        (
            "production_candidate_approved",
            LocalDeploymentCandidateReason::ProductionCandidateApprovalRejected,
        ),
        (
            "release_candidate_approved",
            LocalDeploymentCandidateReason::ReleaseCandidateApprovalRejected,
        ),
        (
            "readiness_approved",
            LocalDeploymentCandidateReason::ReadinessApprovalRejected,
        ),
        (
            "provider_trust_granted",
            LocalDeploymentCandidateReason::ProviderTrustRejected,
        ),
        (
            "provider_output_promoted",
            LocalDeploymentCandidateReason::ProviderOutputPromotionRejected,
        ),
        (
            "replay_repaired",
            LocalDeploymentCandidateReason::ReplayRepairRejected,
        ),
        (
            "recovery_promoted",
            LocalDeploymentCandidateReason::RecoveryPromotionRejected,
        ),
        (
            "action_executed",
            LocalDeploymentCandidateReason::ActionExecutionRejected,
        ),
    ];

    for (field, reason) in cases {
        let mut boundary = valid_boundary();
        match field {
            "deployment_automation_enabled" => {
                boundary.authority_denials.deployment_automation_enabled = true
            }
            "release_artifact_created" => {
                boundary.authority_denials.release_artifact_created = true
            }
            "installer_enabled" => boundary.authority_denials.installer_enabled = true,
            "update_channel_enabled" => {
                boundary.authority_denials.update_channel_enabled = true
            }
            "signing_enabled" => boundary.authority_denials.signing_enabled = true,
            "publishing_enabled" => boundary.authority_denials.publishing_enabled = true,
            "github_release_created" => {
                boundary.authority_denials.github_release_created = true
            }
            "release_tag_created" => boundary.authority_denials.release_tag_created = true,
            "production_deployment_enabled" => {
                boundary.authority_denials.production_deployment_enabled = true
            }
            "public_release_enabled" => {
                boundary.authority_denials.public_release_enabled = true
            }
            "public_use_approved" => boundary.authority_denials.public_use_approved = true,
            "production_human_use_approved" => {
                boundary.authority_denials.production_human_use_approved = true
            }
            "production_candidate_approved" => {
                boundary.authority_denials.production_candidate_approved = true
            }
            "release_candidate_approved" => {
                boundary.authority_denials.release_candidate_approved = true
            }
            "readiness_approved" => boundary.authority_denials.readiness_approved = true,
            "provider_trust_granted" => {
                boundary.authority_denials.provider_trust_granted = true
            }
            "provider_output_promoted" => {
                boundary.authority_denials.provider_output_promoted = true
            }
            "replay_repaired" => boundary.authority_denials.replay_repaired = true,
            "recovery_promoted" => boundary.authority_denials.recovery_promoted = true,
            "action_executed" => boundary.authority_denials.action_executed = true,
            _ => unreachable!(),
        }
        let report = validate_local_deployment_candidate_boundary(&boundary);
        assert_eq!(
            report.status,
            LocalDeploymentCandidateValidationStatus::Rejected
        );
        assert!(report.reasons.contains(&reason), "{field}");
        assert!(!local_deployment_candidate_grants_authority(&report));
    }
}

#[test]
fn phase_116_side_effect_shaped_candidate_rejects_without_authority() {
    let cases: Vec<(&str, LocalDeploymentCandidateReason)> = vec![
        (
            "mutates_filesystem",
            LocalDeploymentCandidateReason::FilesystemMutationRejected,
        ),
        (
            "mutates_permissions",
            LocalDeploymentCandidateReason::PermissionMutationRejected,
        ),
        (
            "opens_network_socket",
            LocalDeploymentCandidateReason::NetworkSocketRejected,
        ),
        (
            "starts_service",
            LocalDeploymentCandidateReason::ServiceStartRejected,
        ),
        (
            "launches_process",
            LocalDeploymentCandidateReason::ProcessLaunchRejected,
        ),
    ];

    for (field, reason) in cases {
        let mut boundary = valid_boundary();
        match field {
            "mutates_filesystem" => boundary.mutates_filesystem = true,
            "mutates_permissions" => boundary.mutates_permissions = true,
            "opens_network_socket" => boundary.opens_network_socket = true,
            "starts_service" => boundary.starts_service = true,
            "launches_process" => boundary.launches_process = true,
            _ => unreachable!(),
        }
        let report = validate_local_deployment_candidate_boundary(&boundary);
        assert_eq!(
            report.status,
            LocalDeploymentCandidateValidationStatus::Rejected
        );
        assert!(report.reasons.contains(&reason), "{field}");
        assert!(!report.mutates_filesystem);
        assert!(!report.mutates_permissions);
        assert!(!report.opens_network_socket);
        assert!(!report.starts_service);
        assert!(!report.launches_process);
    }
}

#[test]
fn phase_116_validation_is_deterministic_across_equivalent_input() {
    let report_one = parse_local_deployment_candidate_payload(&valid_payload());
    let report_two = parse_local_deployment_candidate_payload(&valid_payload());
    assert_eq!(report_one, report_two);
    assert!(report_one.deterministic);
    assert!(report_one.fail_closed);
}

#[test]
fn phase_116_payload_rejects_malformed_and_authority_noise() {
    let report = parse_local_deployment_candidate_payload(
        "local_deployment_candidate\nunknown=value\nprocess_exec=true\n",
    );
    assert_eq!(
        report.status,
        LocalDeploymentCandidateValidationStatus::Rejected
    );
    assert!(report
        .reasons
        .contains(&LocalDeploymentCandidateReason::MalformedCandidate));
    assert!(report
        .reasons
        .contains(&LocalDeploymentCandidateReason::AuthorityBearingCandidateRejected));
}
