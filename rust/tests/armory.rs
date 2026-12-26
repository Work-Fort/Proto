//! Armory's app catalog (`catalog.json` v1) and public API.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::armory::v1::{
    AddAdminRequest, ApproveSubmissionRequest, BlockPublisherRequest, Catalog,
    CreateSubmissionRequest, DelistAppRequest, GetAdminSubmissionResponse, GetAppResponse,
    HealthResponse, ListAdminSubmissionsResponse, ListAdminsResponse, ListAppsResponse,
    ListAuditLogResponse, ListBlockedPublishersResponse, ListCategoriesResponse,
    ListMySubmissionsResponse, MeResponse, RejectSubmissionRequest, SubmissionResponse,
    TransferAppOwnerRequest, UpdateSubmissionRequest, UploadIconResponse,
};
use workfort_proto::workfort::common::v1::Problem;

/// Reads a file and checks that it is written back unchanged.
fn read<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn catalog() {
    for name in [
        "samples/armory/v1/catalog.json",
        "wire/testdata/armory_catalog_v1.json",
    ] {
        let catalog: Catalog = read(name);
        assert_eq!(catalog.schema_version, 1);
        let app = &catalog.apps[0];
        assert_eq!(app.commands[0].usage.as_deref(), Some("<title>"));
        let container = app.container.as_ref().unwrap();
        assert!(container.image.contains(":0.1.0@sha256:"));
        let volumes: Vec<_> = container
            .volumes
            .iter()
            .map(|v| (v.kind.as_str(), v.required))
            .collect();
        assert_eq!(
            volumes,
            [("data", None), ("bind", Some(true)), ("bind", Some(false))]
        );
    }
}

#[test]
fn public_api() {
    let list: ListAppsResponse = read("samples/armory/v1/list_apps_response.json");
    assert_eq!((list.total, list.page, list.limit), (21, 2, 20));
    let app: GetAppResponse = read("samples/armory/v1/get_app_response.json");
    assert_eq!(app.app.unwrap().owner_login, "example-org");
    let categories: ListCategoriesResponse =
        read("samples/armory/v1/list_categories_response.json");
    assert_eq!(categories.categories.len(), 2);
    let health: HealthResponse = read("samples/armory/v1/health_response.json");
    assert_eq!(health.status, "ok");
}

#[test]
fn submissions() {
    let create: CreateSubmissionRequest = read("samples/armory/v1/create_submission_request.json");
    assert_eq!(create.icon_sha256.unwrap().len(), 64);
    assert_eq!(create.app.unwrap().icon_url, None);
    let update: UpdateSubmissionRequest = read("samples/armory/v1/update_submission_request.json");
    assert_eq!(update.expected_revision, Some(1));
    let approve: ApproveSubmissionRequest =
        read("samples/armory/v1/approve_submission_request.json");
    assert_eq!(approve.revision, 2);
    let reject: RejectSubmissionRequest = read("samples/armory/v1/reject_submission_request.json");
    assert_eq!(
        (reject.revision, reject.reason.as_str()),
        (2, "The image is not public")
    );
    for status in ["pending", "rejected"] {
        let response: SubmissionResponse = read(&format!(
            "samples/armory/v1/submission_response_{status}.json"
        ));
        let submission = response.submission.unwrap();
        assert_eq!(
            (submission.status.as_str(), submission.revision),
            (status, 2)
        );
        assert_eq!(submission.submitter_github_id, 583231);
    }
    let mine: ListMySubmissionsResponse =
        read("samples/armory/v1/list_my_submissions_response.json");
    assert_eq!(mine.items[0].submitter_github_login, "example-user");
    let icon: UploadIconResponse = read("samples/armory/v1/upload_icon_response.json");
    assert_eq!(icon.url, format!("/icons/{}.{}", icon.sha256, icon.ext));
}

#[test]
fn session() {
    let me: MeResponse = read("samples/armory/v1/me_response.json");
    assert!(me.authenticated);
    let user = me.user.unwrap();
    assert_eq!(
        (user.github_user_id, user.is_admin, user.is_blocked),
        (583231, true, false)
    );
    let me: MeResponse = read("samples/armory/v1/me_response_signed_out.json");
    assert_eq!((me.authenticated, me.user), (false, None));
}

#[test]
fn review_queue() {
    let list: ListAdminSubmissionsResponse =
        read("samples/armory/v1/list_admin_submissions_response.json");
    assert_eq!((list.total, list.page, list.limit), (22, 1, 2));
    assert_eq!(list.items[1].published_app, None);
    assert!(list.items[1].warnings.is_empty());
    let one: GetAdminSubmissionResponse =
        read("samples/armory/v1/get_admin_submission_response.json");
    let review = one.review.unwrap();
    assert_eq!(review.warnings[0].code, "registry_owner_mismatch");
    assert_eq!(review.published_app.unwrap().version, "0.1.0");
    assert_eq!(review.submission.unwrap().app.unwrap().version, "0.2.0");
}

#[test]
fn errors() {
    let problem: Problem = read("samples/armory/v1/problem.json");
    assert_eq!((problem.status, problem.code.as_str()), (422, "invalid_app"));
    assert_eq!(problem.errors[0].location, "body.app.container.image");
    assert_eq!(problem.errors[1].location, "");
    let problem: Problem = read("samples/armory/v1/problem_minimal.json");
    assert_eq!(problem.detail, "Sign in first");
    assert_eq!((problem.code.as_str(), problem.errors.len()), ("", 0));
}

#[test]
fn administration() {
    let delist: DelistAppRequest = read("samples/armory/v1/delist_app_request.json");
    assert_eq!(delist.reason, "No longer maintained");
    let transfer: TransferAppOwnerRequest =
        read("samples/armory/v1/transfer_app_owner_request.json");
    assert_eq!(transfer.github_user_id, 583231);
    let admin: AddAdminRequest = read("samples/armory/v1/add_admin_request.json");
    assert_eq!(admin.github_user_id, 583231);
    let block: BlockPublisherRequest = read("samples/armory/v1/block_publisher_request.json");
    assert_eq!(block.github_user_id, 583231);

    let admins: ListAdminsResponse = read("samples/armory/v1/list_admins_response.json");
    assert!(admins.items[0].is_bootstrap);
    assert_eq!(admins.items[0].github_login, None);
    assert_eq!(admins.items[1].added_by_github_id, Some(1));
    let blocked: ListBlockedPublishersResponse =
        read("samples/armory/v1/list_blocked_publishers_response.json");
    assert_eq!(blocked.items[0].blocked_by_github_id, 1);
    let log: ListAuditLogResponse = read("samples/armory/v1/list_audit_log_response.json");
    assert_eq!(log.items[0].action, "delist");
    assert!(log.items[0].details.is_some());

    // Clients may send the ID as a number, but never a login in its place.
    let block: BlockPublisherRequest = from_wire_json(r#"{"github_user_id":583231}"#).unwrap();
    assert_eq!(block.github_user_id, 583231);
    assert!(
        from_wire_json::<BlockPublisherRequest>(r#"{"github_user_id":"example-user"}"#).is_err()
    );
}
