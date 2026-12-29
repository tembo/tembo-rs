//! Regression tests for hand-written model customizations (see `src/custom.rs`).

use serde_json::json;
use tembo_rs::models::{
    GithubWorkflowRunFailedFilters, ProjectsCreateBodyResourceSettings, ProjectsRetrieveResponseResourceSettings,
    ProjectsUpdateBody, TriggerFilters,
};

#[test]
fn scanning_alert_assigned_filters_preserve_typed_assignees_and_extensions() {
    let input = json!({
        "repositories": ["tembo/monorepo"],
        "assignees": ["maintainer"],
        "futureField": true
    });
    let filters: tembo_rs::models::GithubScanningAlertAssignedFilters = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(filters.assignees.as_deref(), Some(["maintainer".to_owned()].as_slice()));
    assert_eq!(serde_json::to_value(filters).unwrap(), input);
    let union: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(serde_json::to_value(union).unwrap(), input);
    assert!(
        serde_json::from_value::<tembo_rs::models::GithubScanningAlertAssignedFilters>(json!({ "assignees": [123] }))
            .is_err()
    );
}

#[test]
fn warm_pool_schedule_distinguishes_omitted_null_and_set() {
    let omitted = ProjectsUpdateBody::default();
    assert_eq!(serde_json::to_value(&omitted).unwrap(), json!({}));

    let mut cleared = ProjectsUpdateBody::default();
    cleared.warm_pool_schedule = Some(None);
    assert_eq!(
        serde_json::to_value(&cleared).unwrap(),
        json!({ "warmPoolSchedule": null })
    );

    let schedule = json!({ "timezone": "UTC", "days": [1, 2], "startTime": "09:00", "endTime": "17:00" });
    let set: ProjectsUpdateBody = serde_json::from_value(json!({ "warmPoolSchedule": schedule })).unwrap();
    assert!(matches!(set.warm_pool_schedule, Some(Some(_))));
    assert_eq!(
        serde_json::to_value(&set).unwrap(),
        json!({ "warmPoolSchedule": schedule })
    );

    let null: ProjectsUpdateBody = serde_json::from_value(json!({ "warmPoolSchedule": null })).unwrap();
    assert_eq!(null.warm_pool_schedule, Some(None));
    assert_eq!(
        serde_json::to_value(&null).unwrap(),
        json!({ "warmPoolSchedule": null })
    );

    let absent: ProjectsUpdateBody = serde_json::from_value(json!({})).unwrap();
    assert_eq!(absent.warm_pool_schedule, None);
}

#[test]
fn linear_trigger_filters_retain_typed_access() {
    for input in [
        json!({ "teams": ["team-123"] }),
        json!({ "teams": ["team-123"], "projects": ["project-456"] }),
    ] {
        let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
        let TriggerFilters::LinearIssueCreateFilters(linear) = &filters else {
            panic!("Linear-specific fields must select the Linear filter model");
        };
        assert_eq!(linear.teams.as_deref(), Some(["team-123".to_owned()].as_slice()));
        assert_eq!(serde_json::to_value(filters).unwrap(), input);
    }
}

#[test]
fn new_workflow_fields_select_a_typed_workflow_individually() {
    for input in [
        json!({ "runNames": ["Release v0.2.925"] }),
        json!({ "workflowIds": ["123456"] }),
    ] {
        let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
        assert!(matches!(&filters, TriggerFilters::GithubWorkflowRunCompletedFilters(_)));
        assert_eq!(serde_json::to_value(filters).unwrap(), input);
    }
    let input = json!({ "runNames": ["Release v0.2.925"], "workflowIds": ["123456"] });
    let failed: GithubWorkflowRunFailedFilters = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(
        failed.run_names.as_deref(),
        Some(["Release v0.2.925".to_owned()].as_slice())
    );
    assert_eq!(failed.workflow_ids.as_deref(), Some(["123456".to_owned()].as_slice()));
    assert_eq!(serde_json::to_value(failed).unwrap(), input);
}

#[test]
fn github_workflow_trigger_filters_keep_the_new_typed_fields() {
    let input = json!({
        "repositories": ["tembo/monorepo"],
        "workflowNames": ["Release (prod)"],
        "runNames": ["Release v0.2.925"],
        "workflowIds": ["123456"],
        "branches": ["main"],
        "conclusions": ["success"],
        "events": ["release"]
    });
    let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
    let TriggerFilters::GithubWorkflowRunCompletedFilters(workflow) = &filters else {
        panic!("Workflow-specific fields must select the GitHub workflow filter model");
    };
    assert_eq!(
        workflow.run_names.as_deref(),
        Some(["Release v0.2.925".to_owned()].as_slice())
    );
    assert_eq!(workflow.workflow_ids.as_deref(), Some(["123456".to_owned()].as_slice()));
    assert_eq!(serde_json::to_value(filters).unwrap(), input);
}

#[test]
fn ambiguous_and_extended_linear_trigger_filters_preserve_the_previous_fallback() {
    for input in [
        json!({}),
        json!({ "repositories": ["tembo/monorepo"], "branches": ["main"] }),
        json!({ "teams": ["team-123"], "runNames": ["extension"], "futureField": true }),
    ] {
        let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
        assert!(matches!(&filters, TriggerFilters::LinearIssueCreateFilters(_)));
        assert_eq!(serde_json::to_value(filters).unwrap(), input);
    }
}

#[test]
fn resource_settings_select_the_variant_matching_automatic_sizing() {
    let allocation = json!({ "memoryMinMb": 2048, "memoryMaxMb": 8192, "diskSizeGb": 50 });

    let automatic = json!({ "automaticSizing": true, "allocation": allocation });
    let fixed = json!({ "automaticSizing": false, "allocation": allocation });

    let response: ProjectsRetrieveResponseResourceSettings = serde_json::from_value(automatic.clone()).unwrap();
    assert!(matches!(
        response,
        ProjectsRetrieveResponseResourceSettings::ProjectsRetrieveResponseResourceSettingsVariant1(_)
    ));
    assert_eq!(serde_json::to_value(&response).unwrap(), automatic);

    let response: ProjectsRetrieveResponseResourceSettings = serde_json::from_value(fixed.clone()).unwrap();
    assert!(matches!(
        response,
        ProjectsRetrieveResponseResourceSettings::ProjectsRetrieveResponseResourceSettingsVariant2(_)
    ));
    assert_eq!(serde_json::to_value(&response).unwrap(), fixed);

    let body: ProjectsCreateBodyResourceSettings = serde_json::from_value(fixed.clone()).unwrap();
    assert!(matches!(
        body,
        ProjectsCreateBodyResourceSettings::ProjectsCreateBodyResourceSettingsVariant2(_)
    ));
    assert_eq!(serde_json::to_value(&body).unwrap(), fixed);
}

#[test]
fn non_linear_extensions_can_collide_with_linear_field_names() {
    let input = json!({ "assignees": ["cooper-gadd"], "teams": "external-team" });
    let assigned: tembo_rs::models::GithubIssueAssignedFilters = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(
        assigned.assignees.as_deref(),
        Some(["cooper-gadd".to_owned()].as_slice())
    );
    assert_eq!(serde_json::to_value(assigned).unwrap(), input);

    let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
    assert!(matches!(&filters, TriggerFilters::AtlassianIssueAddedToBoardFilters(_)));
    assert_eq!(serde_json::to_value(filters).unwrap(), input);
}

#[test]
fn fallback_keeps_legacy_variant_order_after_linear_rejection() {
    let input = json!({ "teams": "external-team", "projects": "external-project" });
    let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
    assert!(matches!(&filters, TriggerFilters::GithubPullRequestOpenedFilters(_)));
    assert_eq!(serde_json::to_value(filters).unwrap(), input);
}

#[test]
fn workflow_and_linear_keys_keep_their_existing_precedence() {
    let linear = json!({ "teams": ["team-id"], "runNames": ["Release"], "futureField": { "enabled": true } });
    let filters: TriggerFilters = serde_json::from_value(linear.clone()).unwrap();
    assert!(matches!(&filters, TriggerFilters::LinearIssueCreateFilters(_)));
    assert_eq!(serde_json::to_value(filters).unwrap(), linear);

    let extension = json!({ "teams": "external-team", "runNames": ["Release"] });
    let filters: TriggerFilters = serde_json::from_value(extension.clone()).unwrap();
    assert!(matches!(&filters, TriggerFilters::AtlassianIssueAddedToBoardFilters(_)));
    assert_eq!(serde_json::to_value(filters).unwrap(), extension);
}

#[test]
fn new_integration_filter_fields_and_extensions_round_trip() {
    for input in [
        json!({ "assignees": ["cooper-gadd"] }),
        json!({ "threadActions": ["resolved"], "pullRequests": ["tembo/monorepo#35"] }),
        json!({ "services": ["service-id"], "urgencies": ["high"], "statuses": ["triggered"] }),
        json!({ "teams": ["team-id"], "channels": ["channel-id"], "messageContains": ["outage"] }),
        json!({ "levels": ["error"], "assignedTo": ["user-id"], "actions": ["resolved"] }),
        json!({ "runNames": ["Release"], "pullRequests": ["tembo/monorepo#35"] }),
    ] {
        let mut input = input;
        input
            .as_object_mut()
            .unwrap()
            .insert("futureField".into(), json!({ "nested": [true, 42] }));
        let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(serde_json::to_value(filters).unwrap(), input);
    }
}

#[test]
fn generic_object_fallback_preserves_values_when_all_typed_variants_reject() {
    let input = json!({
        "teams": 1, "projects": 1, "labels": 1, "repositories": 1,
        "states": 1, "openedBy": 1, "assignedTo": 1, "temboIssues": 1,
        "severities": 1, "channels": 1, "refTypes": 1, "reviewStates": 1,
        "messageContains": 1, "priorities": 1, "spaces": 1, "workflowNames": 1,
        "futureField": { "nested": [true, 42] }
    });
    let filters: TriggerFilters = serde_json::from_value(input.clone()).unwrap();
    assert!(matches!(&filters, TriggerFilters::EmptyTriggerFilters(_)));
    assert_eq!(serde_json::to_value(filters).unwrap(), input);
}

#[test]
fn filter_fallback_does_not_accept_non_objects_or_weaken_named_models() {
    for input in [
        json!(null),
        json!(true),
        json!(42),
        json!("filter"),
        json!([]),
        json!([{}]),
    ] {
        assert!(serde_json::from_value::<TriggerFilters>(input).is_err());
    }
    assert!(serde_json::from_str::<TriggerFilters>(r#"{"teams":["unfinished"#).is_err());
    assert!(
        serde_json::from_value::<tembo_rs::models::LinearIssueCreateFilters>(json!({ "teams": "external" })).is_err()
    );
    assert!(
        serde_json::from_value::<tembo_rs::models::GithubIssueAssignedFilters>(json!({ "assignees": 42 })).is_err()
    );
    assert!(serde_json::from_value::<tembo_rs::models::SentryIssueEventFilters>(json!({ "levels": 42 })).is_err());
}
