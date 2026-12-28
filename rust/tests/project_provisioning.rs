//! The contract vectors (project_provisioning.json, delegated_holds.json,
//! ceremonies.json, ceremony_origins.json and certificate_renewals.json in
//! contract-tests), read as the types they name.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort;

/// Reads a body and checks that it is written back unchanged, so that a field
/// that is unknown here fails.
fn check<T: Serialize + DeserializeOwned>(body: &Value) {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    // Rust writes UTC timestamps as "+00:00", the vectors as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    assert_eq!(&serde_json::from_str::<Value>(&got).unwrap(), body);
}

macro_rules! check_as {
    ($name:expr, $body:expr, { $($pkg:ident: $($typ:ident),+;)+ }) => {
        match $name {
            $($(concat!("workfort.", stringify!($pkg), ".v1.", stringify!($typ)) => {
                check::<workfort::$pkg::v1::$typ>($body)
            })+)+
            other => panic!("{other} is missing in this test"),
        }
    };
}

fn check_named(name: &str, body: &Value) {
    // prost writes CSR as Csr.
    check_as!(name.replace("CSR", "Csr").as_str(), body, {
        combine: ApiError, CancelImportRequest, CancelImportResponse, ConditionalDeleteRepoRequest, CreateForgeGrantRequest, CreateForgeGrantResponse, CreateImportSourceRequest, CreateImportSourceResponse, CreateUpstreamPullRequestRequest, CreateUpstreamPullRequestResponse, DeleteImportSourceResponse, GetForgeOperationRequest, GetForgeOperationResponse, GetImportRequest, GetImportResponse, MergePullRequestRequest, MergeUpstreamPullRequestRequest, PreviewRepoProvisioningRequest, PreviewRepoProvisioningResponse, ProvisionRepoRequest, ProvisionRepoResponse, PublishForkBranchRequest, PublishForkBranchResponse, ResumeImportRequest, ResumeImportResponse, RevokeForgePublicationRequest, RevokeForgePublicationResponse, StartImportRequest, StartImportResponse, UpstreamEvent, WorkflowMergeRequest, WorkflowMergeResponse;
        common: Problem, ProvisioningError, ServiceManifest;
        flow: ActionSummary, CancelCeremonyRequest, CeremonyError, CeremonyRequest, CeremonyStatusChanged, ClaimCeremonyRequest, CreateCeremonyRequest, ListCeremoniesResponse, RecordCeremonyReceiptRequest, ConfirmProjectStepRequest, ConfirmProjectStepResponse, CreateHoldRequest, CreateDelegatedHoldRequest, ReleaseDelegatedHoldRequest, GetProjectProvisioningResponse, Hold, HoldConflict, PlanProjectRequest, PlanProjectResponse, ProjectProvisioningProgressEvent, ProvisionFlowProjectRequest, PublicationPolicy, RefreshProjectStepConfirmationRequest, RefreshProjectStepConfirmationResponse, ReleaseHoldRequest, RetryProjectStepRequest, RevokePublicationConsentRequest, StartProjectProvisioningRequest, StartProjectProvisioningResponse, WorkItemPublication;
        hive: ConditionalDeleteAgentRequest, ConditionalDeleteAgentResponse, ConditionalDeleteProjectRequest, ConditionalDeleteProjectResponse, GetAgentEnrollmentRequest, GetAgentEnrollmentResponse, PreviewProjectProvisioningRequest, PreviewProjectProvisioningResponse, ProjectLeadsResponse, ProvisionAgentRequest, ProvisionAgentResponse, ProvisionAgentRuntimeRequest, ProvisionProjectRequest, ProvisionProjectResponse, ProvisionTeamRequest, ProvisionTeamResponse, RenewAgentCertificateRequest, SetProjectLeadsRequest, SignAgentEnrollmentCsrRequest, SignAgentEnrollmentCsrResponse, TeamDirectory;
        issuer: CertificateRenewalError, CompleteCertificateRenewalRequest, CompleteCertificateRenewalResponse, GetCertificateRenewalStatusResponse, PrepareCertificateRenewalRequest, PrepareCertificateRenewalResponse, RetryCertificateRenewalInstallRequest, RetryCertificateRenewalInstallResponse;
        nexus: ConditionalDeleteDriveRequest, EnrollDriveCredentialRequest;
        pylon: AdminError, CeremonyOriginError, CreateCeremonyOriginRequest, CreateCeremonyOriginResponse, DeleteCeremonyOriginRequest, DeleteCeremonyOriginResponse, DiscoveryResponse, GetCeremonyOriginResponse, ListCeremonyOriginsResponse, PatchSettingsRequest, ServiceList, ServiceSpec, Settings, UpdateCeremonyOriginRequest, UpdateCeremonyOriginResponse;
        sharkfin: ConditionalArchiveChannelRequest, ConditionalArchiveChannelResponse, PreviewChannelProvisioningRequest, PreviewChannelProvisioningResponse, ProvisionChannelRequest, ProvisionChannelResponse;
    });
}

/// Checks every body of a file and returns how many there are.
fn check_file(file: &str) -> usize {
    let path = format!("{}/../contract-tests/{file}", env!("CARGO_MANIFEST_DIR"));
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut bodies = 0;
    for vector in doc["vectors"].as_array().unwrap() {
        for step in vector["steps"].as_array().unwrap() {
            // A value that doesn't exist: only servers have to handle it.
            let unknown = step["unknown_enum_value"] == true;
            for (typ, body, skip) in [
                (&step["request_type"], &step["request"], unknown),
                (&step["message_type"], &step["message"], false),
                (
                    &step["expect"]["response_type"],
                    &step["expect"]["response"],
                    false,
                ),
            ] {
                if let (Some(typ), false) = (typ.as_str(), skip) {
                    check_named(typ, body);
                    bodies += 1;
                }
            }
        }
    }
    bodies
}

#[test]
fn vectors() {
    let bodies = check_file("project_provisioning.json");
    assert!(bodies > 100, "only {bodies} bodies");
}

#[test]
fn delegated_hold_vectors() {
    let bodies = check_file("delegated_holds.json");
    assert!(bodies > 40, "only {bodies} bodies");
}

#[test]
fn ceremony_vectors() {
    let bodies = check_file("ceremonies.json");
    assert!(bodies > 150, "only {bodies} bodies");
}

#[test]
fn ceremony_origin_vectors() {
    let bodies = check_file("ceremony_origins.json");
    assert!(bodies > 80, "only {bodies} bodies");
}

#[test]
fn certificate_renewal_vectors() {
    let bodies = check_file("certificate_renewals.json");
    assert!(bodies > 100, "only {bodies} bodies");
}
