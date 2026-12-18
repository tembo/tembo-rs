use serde_json::json;
use tembo_rs::models::{BotsCreateBody, BotsCreateBodyTemplateId, BotsUpdateBody};

#[test]
fn template_creation_omits_the_name_and_preserves_explicit_overrides() {
    let body = BotsCreateBody::new()
        .with_project_id("project-one")
        .with_template_id(BotsCreateBodyTemplateId::PolishEngineer);
    assert_eq!(
        serde_json::to_value(&body).unwrap(),
        json!({ "projectId": "project-one", "templateId": "polish-engineer" })
    );
    let overridden = body.with_name("My engineer");
    assert_eq!(serde_json::to_value(overridden).unwrap()["name"], "My engineer");
    let named = BotsCreateBody::new().with_project_id("project-one").with_name("My Bot");
    assert_eq!(
        serde_json::to_value(named).unwrap(),
        json!({ "projectId": "project-one", "name": "My Bot" })
    );
    let mut projectless = BotsCreateBody::new().with_template_id(BotsCreateBodyTemplateId::PolishEngineer);
    assert_eq!(
        serde_json::to_value(&projectless).unwrap(),
        json!({ "templateId": "polish-engineer" })
    );
    projectless.project_id = Some(None);
    assert_eq!(
        serde_json::to_value(&projectless).unwrap(),
        json!({ "projectId": null, "templateId": "polish-engineer" })
    );
    let mut update = BotsUpdateBody::new();
    assert_eq!(serde_json::to_value(&update).unwrap(), json!({}));
    update.project_id = Some(None);
    assert_eq!(serde_json::to_value(&update).unwrap(), json!({ "projectId": null }));
    let restored: BotsUpdateBody = serde_json::from_value(json!({ "projectId": null })).unwrap();
    assert_eq!(restored.project_id, Some(None));
}

#[cfg(feature = "mock")]
#[tokio::test]
async fn template_discovery_preserves_pagination_and_escapes_template_ids() {
    use tembo_rs::Tembo;
    use tembo_rs::transport::{InstantSleep, MockTransport};

    let mock = MockTransport::new();
    mock.enqueue(200, r#"{"items":[],"nextCursor":null}"#);
    mock.enqueue(
        200,
        json!({
            "id": "polish-engineer", "name": "Polish engineer", "category": "Engineering",
            "description": "Polish", "instructions": "Improve the product",
            "look": { "kind": "head", "shape": "orb", "color": "#E5484D" },
            "featured": true, "worksWith": [], "steps": [],
            "model": null, "effort": null, "fastMode": false
        })
        .to_string(),
    );
    let client = Tembo::builder()
        .base_url("https://mock.invalid")
        .transport(mock.clone())
        .sleeper(InstantSleep)
        .max_retries(0)
        .api_key("test-key")
        .build()
        .unwrap();
    let page = client
        .bots()
        .templates()
        .list()
        .cursor("polish-engineer")
        .limit(2)
        .send()
        .await
        .unwrap();
    assert!(page.items.is_empty());
    let template = client.bots().templates().retrieve("template/one").send().await.unwrap();
    assert_eq!(template.name, "Polish engineer");
    let requests = mock.requests();
    let list_url = url::Url::parse(&requests[0].uri.to_string()).unwrap();
    assert_eq!(list_url.path(), "/v1/bots/templates");
    assert!(
        list_url
            .query_pairs()
            .any(|(key, value)| key == "cursor" && value == "polish-engineer")
    );
    assert!(
        list_url
            .query_pairs()
            .any(|(key, value)| key == "limit" && value == "2")
    );
    assert_eq!(
        url::Url::parse(&requests[1].uri.to_string()).unwrap().path(),
        "/v1/bots/templates/template%2Fone"
    );
}
