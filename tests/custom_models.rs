//! Regression tests for hand-written model customizations (see `src/custom.rs`).

use serde_json::json;
use tembo_rs::models::{
    GithubWorkflowRunFailedFilters, ProjectsCreateBodyResourceSettings, ProjectsRetrieveResponseResourceSettings,
    ProjectsUpdateBody, TriggerFilters,
};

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
