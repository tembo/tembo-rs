use serde_json::json;
use tembo_rs::models::{BotsCreateBody, BotsUpdateBody, SkillsCreateBody};

#[test]
fn bot_compaction_preserves_omitted_null_and_numeric_limits() {
    let omitted = BotsUpdateBody::new();
    assert_eq!(omitted.compact_at_tokens, None);
    assert_eq!(serde_json::to_value(omitted).unwrap(), json!({}));

    let cleared: BotsUpdateBody = serde_json::from_value(json!({ "compactAtTokens": null })).unwrap();
    assert_eq!(cleared.compact_at_tokens, Some(None));
    assert_eq!(
        serde_json::to_value(cleared).unwrap(),
        json!({ "compactAtTokens": null })
    );

    let bounded: BotsCreateBody =
        serde_json::from_value(json!({ "name": "Review", "compactAtTokens": 100_000 })).unwrap();
    assert_eq!(bounded.compact_at_tokens, Some(Some(100_000)));
    assert_eq!(
        serde_json::to_value(bounded).unwrap(),
        json!({ "name": "Review", "compactAtTokens": 100_000 })
    );
    assert!(serde_json::from_value::<BotsUpdateBody>(json!({ "compactAtTokens": "100000" })).is_err());
}

#[test]
fn skill_creation_preserves_each_typed_sharing_audience() {
    let input = json!({
        "name": "Review", "description": "Review code",
        "files": [{ "filename": "SKILL.md", "content": "Review code." }],
        "share": [
            { "type": "user", "id": "member-one" },
            { "type": "team", "id": "team-one" },
            { "type": "organization" }
        ]
    });
    let body: SkillsCreateBody = serde_json::from_value(input.clone()).unwrap();
    assert_eq!(body.share.as_ref().unwrap().len(), 3);
    assert_eq!(serde_json::to_value(body).unwrap(), input);

    let mut invalid = input;
    invalid["share"] = json!([{ "type": "user" }]);
    assert!(serde_json::from_value::<SkillsCreateBody>(invalid).is_err());
}
