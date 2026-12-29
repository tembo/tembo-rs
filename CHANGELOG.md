# Changelog

## [0.31.0](https://github.com/tembo/tembo-rs/compare/v0.30.0...v0.31.0) (2026-12-29)


### ⚠ BREAKING CHANGES

* **api:** 2 breaking changes to the SDK surface.
    - variants `models::TriggerFilters.Variant57` — variant only in before (breaking: removed; Variant62, GithubScanningAlertAssignedFilters appeared in its place, likely a rename)
    - variants `models::TriggerFiltersOutput.Variant57` — variant only in before (breaking: removed; Variant62, GithubScanningAlertAssignedFilters appeared in its place, likely a rename)

### Features

* **api:** preserve assigned scanning alert filter semantics ([a54363d](https://github.com/tembo/tembo-rs/commit/a54363d16a445693449182098a38ecd4f84fbc09))
* **api:** update SDK surface (8 changes) ([b214591](https://github.com/tembo/tembo-rs/commit/b214591e9f1f2ed16ae41e134af46e7581b28cae))

## [0.30.0](https://github.com/tembo/tembo-rs/compare/v0.29.0...v0.30.0) (2026-12-23)


### ⚠ BREAKING CHANGES

* **api:** 4 breaking changes to the SDK surface.
    - variants `models::TriggerFilters.Variant55` — variant only in before (breaking: removed; Variant60, Variant61, GithubCodeScanningAlertFilters (and 1 more) appeared in its place, likely a rename)
    - variants `models::TriggerFilters.Variant56` — variant only in before (breaking: removed; Variant60, Variant61, GithubCodeScanningAlertFilters (and 1 more) appeared in its place, likely a rename)
    - variants `models::TriggerFiltersOutput.Variant55` — variant only in before (breaking: removed; Variant60, Variant61, GithubCodeScanningAlertFilters (and 1 more) appeared in its place, likely a rename)
    - …and 1 more breaking change (see the commit body)

### Features

* **api:** update SDK surface (42 changes) ([130498b](https://github.com/tembo/tembo-rs/commit/130498bc4d881cedd5bb9e51418acd12aa56cccd))


### Chores

* **api:** update SDK repository content ([fcf41fd](https://github.com/tembo/tembo-rs/commit/fcf41fda2c1a15ea03bace1b5695965f78c11cc5))

## [0.29.0](https://github.com/tembo/tembo-rs/compare/v0.28.0...v0.29.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **api:** 79 breaking changes to the SDK surface.
    - params `models::MessagesCreateResponse2.new` — argument 7 (`error`) retyped (breaking: changed in a way existing callers can observe)
    - params `models::MessagesCreateResponse2.new` — argument 8 (`events`) retyped (breaking: changed in a way existing callers can observe)
    - params `models::MessagesCreateResponse2.new` — argument 10 (`waiting`) retyped (breaking: changed in a way existing callers can observe)
    - …and 76 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (311 changes) ([b8391c1](https://github.com/tembo/tembo-rs/commit/b8391c1b05b48a68026e8d249ff198c76ecf46ef))

## [0.28.0](https://github.com/tembo/tembo-rs/compare/v0.27.0...v0.28.0) (2026-12-18)


### ⚠ BREAKING CHANGES

* **api:** 6 breaking changes to the SDK surface.
    - fields `models::BotsCreateBody.project_id` — field retyped (breaking: changed in a way existing callers can observe)
    - params `models::BotsCreateBody.new` — argument 1 (`project_id`) only in before (breaking: the new snapshot no longer has it)
    - fields `models::BotsUpdateBody.project_id` — field retyped (breaking: changed in a way existing callers can observe)
    - …and 3 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (16 changes) ([0af1dcc](https://github.com/tembo/tembo-rs/commit/0af1dcc2cbbfa386b8ebe3fd556c393f6793586d))


### Chores

* **api:** update SDK repository content ([3f3190c](https://github.com/tembo/tembo-rs/commit/3f3190ceaeba224f8f9057d1562c35f3367ebc48))


### Documentation

* **bots:** preserve a valid named creation example ([fed2559](https://github.com/tembo/tembo-rs/commit/fed25590877de46e4b4c7bd87bb477887a28572b))

## [0.27.0](https://github.com/tembo/tembo-rs/compare/v0.26.0...v0.27.0) (2026-12-17)


### ⚠ BREAKING CHANGES

* **api:** 30 breaking changes to the SDK surface.
    - params `models::BotsCreateResponse.new` — argument 12 (`inference_fallback`) retyped (breaking: changed in a way existing callers can observe)
    - params `models::BotsCreateResponse.new` — argument 13 (`created_by`) retyped (breaking: changed in a way existing callers can observe)
    - params `models::BotsCreateResponse.new` — new required argument 15 (`updated_at`) in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - …and 27 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (71 changes) ([052e664](https://github.com/tembo/tembo-rs/commit/052e664d471875f09c26418a1ab49db46c52c364))

## [0.26.0](https://github.com/tembo/tembo-rs/compare/v0.25.0...v0.26.0) (2026-12-16)


### ⚠ BREAKING CHANGES

* **api:** 69 breaking changes to the SDK surface.
    - fields `models::IntegrationsCreateBodyVariant10.instance_name` — field only in before (breaking: removed; organization_name, client_secret, organization_id (and 1 more) appeared in its place, likely a rename)
    - fields `models::IntegrationsCreateBodyVariant10.oauth_client_id` — field only in before (breaking: removed; client_id, organization_id, organization_name (and 1 more) appeared in its place, likely a rename)
    - fields `models::IntegrationsCreateBodyVariant10.oauth_client_secret` — field only in before (breaking: removed; client_secret, organization_name, organization_id (and 1 more) appeared in its place, likely a rename)
    - …and 66 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (326 changes) ([d4ff7c2](https://github.com/tembo/tembo-rs/commit/d4ff7c264f3e6c593784553ea72704b0ad2f1391))


### Bug Fixes

* **models:** preserve trigger selection across union reordering ([3e839e9](https://github.com/tembo/tembo-rs/commit/3e839e905584d5fe761e9691309bde1419819315))
* **models:** retain legacy filter deserialization fallbacks ([2c0e6fe](https://github.com/tembo/tembo-rs/commit/2c0e6fef02e06954efc1124a2eb4617333ea3aaf))

## [0.25.0](https://github.com/tembo/tembo-rs/compare/v0.24.0...v0.25.0) (2026-12-16)


### ⚠ BREAKING CHANGES

* **api:** 7 breaking changes to the SDK surface.
    - types `resources::templates::ListRequestBuilder` — struct only in before (breaking: the new snapshot no longer has it)
    - types `resources::templates::RetrieveRequestBuilder` — struct only in before (breaking: the new snapshot no longer has it)
    - types `resources::templates::TemplatesResource` — struct only in before (breaking: the new snapshot no longer has it)
    - …and 4 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (57 changes) ([e8e018b](https://github.com/tembo/tembo-rs/commit/e8e018b16e4024777eccbe0c5cd4e564f5e0e2a0))


### Chores

* **api:** update generated SDK content ([f573378](https://github.com/tembo/tembo-rs/commit/f573378a9bb6caaeb125cea7d76acbc4289fa3eb))
* **api:** update SDK repository content ([f184d88](https://github.com/tembo/tembo-rs/commit/f184d88f4ca8415a06e6a2f445e0a83284a58497))

## [0.24.0](https://github.com/tembo/tembo-rs/compare/v0.23.0...v0.24.0) (2026-12-15)


### ⚠ BREAKING CHANGES

* **api:** 2 breaking changes to the SDK surface.
    - params `models::BotsListResponseItemRunningSession.new` — new required argument 3 (`needs_input`) in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - params `models::MessagesListResponse2RunningSession.new` — new required argument 3 (`needs_input`) in after; existing calls lack it (breaking: changed in a way existing callers can observe)

### Features

* **api:** update SDK surface (67 changes) ([4f38c7f](https://github.com/tembo/tembo-rs/commit/4f38c7f822b27bb6023162cf871a19f01b6c2d56))


### Bug Fixes

* **models:** preserve typed trigger filter variants ([a88dff1](https://github.com/tembo/tembo-rs/commit/a88dff1ddc9dba9c7cfcca6d97a494dc9f79cc2f))


### Chores

* **api:** update SDK repository content ([2fadf7f](https://github.com/tembo/tembo-rs/commit/2fadf7fb6de4d5008786f31a0966c3ca4fa38a76))

## [0.23.0](https://github.com/tembo/tembo-rs/compare/v0.22.1...v0.23.0) (2026-12-15)


### ⚠ BREAKING CHANGES

* **api:** 22 breaking changes to the SDK surface.
    - fields `models::IntegrationsCreateBodyVariant7.signing_secret` — field retyped (breaking: changed in a way existing callers can observe)
    - params `models::IntegrationsCreateBodyVariant7.new` — argument 2 (`r#type`) only in before (breaking: the new snapshot no longer has it)
    - params `models::IntegrationsCreateBodyVariant7.new` — positional arguments moved (r#type); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - …and 19 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (389 changes) ([c361ba6](https://github.com/tembo/tembo-rs/commit/c361ba6b1e259201da12948d23d165255c733e6e))

## [0.22.1](https://github.com/tembo/tembo-rs/compare/v0.22.0...v0.22.1) (2026-12-14)


### Chores

* **api:** update generated SDK content ([7d45234](https://github.com/tembo/tembo-rs/commit/7d452349e3d04356edad49a9441f21e549cfb2a6))

## [0.22.0](https://github.com/tembo/tembo-rs/compare/v0.21.0...v0.22.0) (2026-12-10)


### ⚠ BREAKING CHANGES

* **api:** 66 breaking changes to the SDK surface.
    - types `SettingsUpdateBodyEgressPolicy` — reexport only in before (breaking: removed; MessagesCreateResponseMessageBot, MessagesListResponseItemBot, MessagesRetrieveResponseBot (and 7 more) appeared in its place, likely a rename)
    - types `SettingsUpdateBodyEgressPolicyMode` — reexport only in before (breaking: removed; AutomationsCreateBodyInferenceSource, AutomationsUpdateBodyInferenceSource, MessagesCreateResponseMessageBot (and 7 more) appeared in its place, likely a rename)
    - types `SettingsUpdateBodyEgressPolicyPreset` — reexport only in before (breaking: removed; AutomationsCreateBodyInferenceSource, AutomationsUpdateBodyInferenceSource, MessagesCreateResponseMessageBot (and 7 more) appeared in its place, likely a rename)
    - …and 63 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (245 changes) ([e40b8a3](https://github.com/tembo/tembo-rs/commit/e40b8a35931f85568c724ec3ee6dd8ecf65aabfe))

## [0.21.0](https://github.com/tembo/tembo-rs/compare/v0.20.0...v0.21.0) (2026-12-08)


### ⚠ BREAKING CHANGES

* **api:** 45 breaking changes to the SDK surface.
    - types `IntegrationsCreateBodyVariant4Protocol` — reexport only in before (breaking: removed; IntegrationsCreateBodyVariant5Protocol, IntegrationsCreateBodyVariant9, SubscriptionsRetrieveResponseAntigravity (and 9 more) appeared in its place, likely a rename)
    - types `models::IntegrationsCreateBodyVariant4Protocol` — enum only in before (breaking: removed; IntegrationsCreateBodyVariant5Protocol, IntegrationsCreateBodyVariant9, SubscriptionsRetrieveResponseAntigravity (and 9 more) appeared in its place, likely a rename)
    - fields `models::IntegrationsCreateBodyVariant3.access_token` — field only in before (breaking: removed; signing_secret appeared in its place, likely a rename)
    - …and 42 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (106 changes) ([a9cd785](https://github.com/tembo/tembo-rs/commit/a9cd78515e50a5701e3ba8d546b7d785579715bf))

## [0.20.0](https://github.com/tembo/tembo-rs/compare/v0.19.0...v0.20.0) (2026-12-06)


### ⚠ BREAKING CHANGES

* **api:** 14 breaking changes to the SDK surface.
    - params `models::BillingListUsageResponseItemVariant1.new` — argument 10 (`provider_inference_credits`) retyped (breaking: changed in a way existing callers can observe)
    - params `models::BillingListUsageResponseItemVariant1.new` — new required argument 11 (`subscription_inference`) in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - params `models::BillingListUsageResponseItemVariant1.new` — new required argument 12 (`r#type`) in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - …and 11 more breaking changes (see the commit body)

### Features

* **api:** update SDK surface (1185 changes) ([7bfba3d](https://github.com/tembo/tembo-rs/commit/7bfba3dca507fbf7a0a95861f3ca5f0274be0ea5))

## [0.19.0](https://github.com/tembo/tembo-rs/compare/v0.18.0...v0.19.0) (2026-12-04)


### Features

* **api:** update SDK surface (1 change) ([3d21151](https://github.com/tembo/tembo-rs/commit/3d2115129b4a62b34542f65ed3caac0417686c6c))

## [0.18.0](https://github.com/tembo/tembo-rs/compare/v0.17.1...v0.18.0) (2026-12-04)


### ⚠ BREAKING CHANGES

* **api:** 263 breaking changes to the SDK surface.
    - types `AgentRunEventPayload` — reexport only in before (breaking: removed; AutomationRunEventPayload, AutomationsCreateBody, AutomationsUpdateBody (and 145 more) appeared in its place, likely a rename)
    - types `AgentState` — reexport only in before (breaking: removed; AutomationState, SharesCreateBody5, SharesCreateBody6 (and 145 more) appeared in its place, likely a rename)
    - types `AgentsCreateBody` — reexport only in before (breaking: removed; CommentsCreateBody, AutomationsCreateBody, CommentsUpdateBody (and 145 more) appeared in its place, likely a rename)
    - …and 260 more breaking changes (see the commit body)

### Features

* **api:** remove types `AgentRunEventPayload` (+1536 more changes) ([57252dd](https://github.com/tembo/tembo-rs/commit/57252dd851cf14fcce0ca5b3854337f6f35aefd1))

## [0.17.1](https://github.com/tembo/tembo-rs/compare/v0.17.0...v0.17.1) (2026-11-25)


### Chores

* **release:** prepare Rust publish recovery ([24bb5ca](https://github.com/tembo/tembo-rs/commit/24bb5cacc11bc500c33dbf989eb7236db8938c8d))

## [0.17.0](https://github.com/tembo/tembo-rs/compare/v0.16.0...v0.17.0) (2026-11-25)


### ⚠ BREAKING CHANGES

* **api:** 133 breaking changes to the SDK surface.
    - fields models::IntegrationsCreateBodyVariant6.client_id — field only in before (breaking: removed; signing_secret appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant6.client_secret — field only in before (breaking: removed; signing_secret appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant6.organization_id — field only in before (breaking: removed; signing_secret appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant6.organization_name — field only in before (breaking: removed; signing_secret appeared in its place, likely a rename)
    - methods models::IntegrationsCreateBodyVariant6.with_organization_name — only in before (breaking: the new snapshot no longer has it)
    - params models::IntegrationsCreateBodyVariant6.new/#2 — argument organization_id only in before (breaking: the new snapshot no longer has it)
    - params models::IntegrationsCreateBodyVariant6.new/#3 — argument r#type only in before (breaking: the new snapshot no longer has it)
    - params models::IntegrationsCreateBodyVariant6.new — positional arguments moved (r#type); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - fields models::IntegrationsCreateBodyVariant7.instance_name — field only in before (breaking: removed; organization_name, client_secret, organization_id (and 1 more) appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant7.oauth_client_id — field only in before (breaking: removed; client_id, organization_id, organization_name (and 1 more) appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant7.oauth_client_secret — field only in before (breaking: removed; client_secret, organization_name, organization_id (and 1 more) appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant7.tags — field only in before (breaking: removed; client_id, client_secret, organization_id (and 1 more) appeared in its place, likely a rename)
    - fields models::IntegrationsCreateBodyVariant7.tailnet — field only in before (breaking: removed; client_id, client_secret, organization_id (and 1 more) appeared in its place, likely a rename)
    - methods models::IntegrationsCreateBodyVariant7.with_tailnet — only in before (breaking: removed; with_organization_name appeared in its place, likely a rename)
    - params models::IntegrationsCreateBodyVariant7.new/#3 — argument r#type retyped (breaking: changed in a way existing callers can observe)
    - params models::IntegrationsCreateBodyVariant7.new/#4 — argument r#type only in before (breaking: the new snapshot no longer has it)
    - params models::IntegrationsCreateBodyVariant7.new — positional arguments moved (r#type); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new/#6 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new/#7 — argument created_by retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new/#9 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new/#10 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsCreateResponseVariant1Resource.new — positional arguments moved (created_at, updated_at, last_queued_at, created_by, project_id, level, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new/#6 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new/#7 — argument created_by retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new/#9 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new/#10 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::PinsListResponseResourceVariant1Resource.new — positional arguments moved (created_at, updated_at, last_queued_at, created_by, project_id, level, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#1 — argument artifact_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#2 — argument base_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#5 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#7 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#9 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#10 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#11 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#12 — argument mode retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#13 — argument parent_session_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#15 — argument sandbox_size retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#16 — argument session_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#17 — argument target_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#18 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#19 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#20 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new/#21 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsCreateResponse.new — positional arguments moved (artifact_type, base_branch, branch_name, created_at, external_id, external_url, id, kind, last_queued_at, last_seen_at, level, mode, parent_session_id, project_id, sandbox_size, session_type, target_branch, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#1 — argument artifact_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#2 — argument base_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#5 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#7 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#9 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#10 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#11 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#12 — argument mode retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#13 — argument parent_session_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#15 — argument sandbox_size retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#16 — argument session_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#17 — argument target_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#18 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#19 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#20 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new/#21 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsForkResponse.new — positional arguments moved (artifact_type, base_branch, branch_name, created_at, external_id, external_url, id, kind, last_queued_at, last_seen_at, level, mode, parent_session_id, project_id, sandbox_size, session_type, target_branch, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#1 — argument artifact_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#2 — argument base_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#5 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#7 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#9 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#10 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#11 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#12 — argument mode retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#13 — argument parent_session_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#15 — argument sandbox_size retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#16 — argument session_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#17 — argument target_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#18 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#19 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#20 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new/#21 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsImportResponse.new — positional arguments moved (artifact_type, base_branch, branch_name, created_at, external_id, external_url, id, kind, last_queued_at, last_seen_at, level, mode, parent_session_id, project_id, sandbox_size, session_type, target_branch, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#1 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#2 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#3 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#5 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#6 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#7 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#8 — argument project_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#9 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#10 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#11 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new/#12 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsListResponseItem.new — positional arguments moved (created_at, external_id, id, kind, last_queued_at, last_seen_at, level, project_id, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#1 — argument artifact_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#2 — argument base_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#5 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#7 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#9 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#10 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#11 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#12 — argument mode retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#13 — argument parent_session_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#15 — argument sandbox_size retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#16 — argument session_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#17 — argument target_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#18 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#19 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#20 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new/#21 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsRetrieveResponse.new — positional arguments moved (artifact_type, base_branch, branch_name, created_at, external_id, external_url, id, kind, last_queued_at, last_seen_at, level, mode, parent_session_id, project_id, sandbox_size, session_type, target_branch, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#1 — argument artifact_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#2 — argument base_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#4 — argument created_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#5 — argument external_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#7 — argument id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#9 — argument last_queued_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#10 — argument last_seen_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#11 — argument level retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#12 — argument mode retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#13 — argument parent_session_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#15 — argument sandbox_size retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#16 — argument session_type retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#17 — argument target_branch retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#18 — argument title retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#19 — argument updated_at retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#20 — argument visibility retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new/#21 — argument agent_id retyped (breaking: changed in a way existing callers can observe)
    - params models::SessionsUpdateResponse.new — positional arguments moved (artifact_type, base_branch, branch_name, created_at, external_id, external_url, id, kind, last_queued_at, last_seen_at, level, mode, parent_session_id, project_id, sandbox_size, session_type, target_branch, title, updated_at, visibility, agent_id); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - variants models::TriggerFilters.Variant45 — variant only in before (breaking: removed; Variant50, SazabiIssueFilters appeared in its place, likely a rename)
    - variants models::TriggerFiltersOutput.Variant45 — variant only in before (breaking: removed; Variant50, SazabiIssueFilters appeared in its place, likely a rename)

### Features

* **api:** update SDK surface (210 changes) ([59e8c4c](https://github.com/tembo/tembo-rs/commit/59e8c4cf5580be58e3002eff1a271ec7567104f4))

## [0.16.0](https://github.com/tembo/tembo-rs/compare/v0.15.0...v0.16.0) (2026-11-23)


### ⚠ BREAKING CHANGES

* **api:** 2 breaking changes to the SDK surface.
    - variants models::TriggerFilters.Variant44 — variant only in before (breaking: removed; Variant49, GithubDependabotAlertAssignedFilters appeared in its place, likely a rename)
    - variants models::TriggerFiltersOutput.Variant44 — variant only in before (breaking: removed; Variant49, GithubDependabotAlertAssignedFilters appeared in its place, likely a rename)

### Features

* **api:** update SDK surface (14 changes) ([cea578d](https://github.com/tembo/tembo-rs/commit/cea578dd8ebe5f828027f325665c358793ebc2db))

## [0.15.0](https://github.com/tembo/tembo-rs/compare/v0.14.0...v0.15.0) (2026-11-22)


### ⚠ BREAKING CHANGES

* **api:** 187 breaking changes to the SDK surface.
    - types resources::shares::CreateRequestBuilder — struct only in before (breaking: the new snapshot no longer has it)
    - types resources::shares::DeleteRequestBuilder — struct only in before (breaking: the new snapshot no longer has it)
    - types resources::shares::ListRequestBuilder — struct only in before (breaking: the new snapshot no longer has it)
    - types resources::shares::SharesResource — struct only in before (breaking: the new snapshot no longer has it)
    - params models::BillingListUsageResponseItemVariant1.new/#8 — argument total_credits retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant1.new/#9 — new required argument r#type in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant1.new — positional arguments moved (compute_credits, total_credits, r#type); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - fields models::BillingListUsageResponseItemVariant2.cpu — field only in before (breaking: removed; model, platform, os_version (and 3 more) appeared in its place, likely a rename)
    - fields models::BillingListUsageResponseItemVariant2.memory_mb — field only in before (breaking: removed; os_version, platform, session_id (and 3 more) appeared in its place, likely a rename)
    - fields models::BillingListUsageResponseItemVariant2.runtime_ms — field only in before (breaking: removed; os_version, session_id, billed_seconds (and 3 more) appeared in its place, likely a rename)
    - fields models::BillingListUsageResponseItemVariant2.virtual_machine_id — field only in before (breaking: removed; session_id, billed_seconds, session_title (and 3 more) appeared in its place, likely a rename)
    - params models::BillingListUsageResponseItemVariant2.new/#2 — argument session_title retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#3 — argument platform retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#4 — argument model retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#5 — argument os_version retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#6 — argument started_at retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#7 — argument ended_at retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#8 — argument billed_seconds retyped (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#9 — new required argument compute_credits in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new/#10 — new required argument r#type in after; existing calls lack it (breaking: changed in a way existing callers can observe)
    - params models::BillingListUsageResponseItemVariant2.new — positional arguments moved (started_at, ended_at, compute_credits, r#type); existing calls pass each value in another slot (breaking: changed in a way existing callers can observe)
    - params models::ModelsListResponseItem.new/#3 — argument provider retyped (breaking: changed in a way existing call…

### Features

* **api:** update SDK surface (432 changes) ([f80ec97](https://github.com/tembo/tembo-rs/commit/f80ec97b7b5920f7a39902ef642c194ce7811dc9))

## [0.14.0](https://github.com/tembo/tembo-rs/compare/v0.13.0...v0.14.0) (2026-11-20)


### ⚠ BREAKING CHANGES

* **api:** 6 breaking changes to the SDK surface.
    - variants models::TriggerFilters.Variant41 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)
    - variants models::TriggerFilters.Variant42 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)
    - variants models::TriggerFilters.Variant43 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)
    - variants models::TriggerFiltersOutput.Variant41 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)
    - variants models::TriggerFiltersOutput.Variant42 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)
    - variants models::TriggerFiltersOutput.Variant43 — variant only in before (breaking: removed; Variant46, Variant47, Variant48 (and 3 more) appeared in its place, likely a rename)

### Features

* **api:** update SDK surface (34 changes) ([d057195](https://github.com/tembo/tembo-rs/commit/d057195ef87b11784fad43cc26e119cb042e899e))

## [0.13.0](https://github.com/tembo/tembo-rs/compare/v0.12.0...v0.13.0) (2026-11-18)


### ⚠ BREAKING CHANGES

* **api:** 46 breaking changes to the SDK surface.
    - Serialization or defaults of query param `enabled` on `repositories.list` changed.
    - Property `tip_tap_ordered_list_node.attrs` validation changed (`start.minimum` none → `-9007199254740991`, `start.maximum` none → `9007199254740991`).
    - Property `session_event_data.index` validation changed (`minimum` none → `-9007199254740991`, `maximum` none → `9007199254740991`).
    - Property `session_event_data.sequenceNumber` validation changed (`minimum` none → `-9007199254740991`, `maximum` none → `9007199254740991`).
    - Schema `atlassian_issue_added_to_board_filters` shape changed.
    - Schema `atlassian_issue_assigned_to_user_filters` shape changed.
    - Schema `atlassian_issue_comment_created_filters` shape changed.
    - Schema `atlassian_issue_created_filters` shape changed.
    - Schema `atlassian_issue_label_added_filters` shape changed.
    - Schema `atlassian_issue_status_changed_filters` shape changed.
    - Schema `atlassian_issue_updated_filters` shape changed.
    - Schema `bitbucket_pull_request_opened_filters` shape changed.
    - Schema `github_create_filters` shape changed.
    - Schema `github_issue_closed_filters` shape changed.
    - Schema `github_issue_comment_created_filters` shape changed.
    - Schema `github_issue_opened_filters` shape changed.
    - Schema `github_pull_request_closed_filters` shape changed.
    - Schema `github_pull_request_merged_filters` shape changed.
    - Schema `github_pull_request_opened_filters` shape changed.
    - Schema `github_pull_request_ready_for_review_filters` shape changed.
    - Schema `github_release_published_filters` shape changed.
    - Schema `github_pull_request_synchronize_filters` shape changed.
    - Schema `github_tembo_pull_request_opened_filters` shape changed.
    - Schema `github_workflow_run_failed_filters` shape changed.
    - Schema `github_workflow_run_completed_filters` shape changed.
    - Schema `gitlab_bot_merge_request_comment_filters` shape changed.
    - Schema `gitlab_issue_closed_filters` shape changed.
    - Schema `gitlab_issue_opened_filters` shape changed.
    - Schema `gitlab_issue_label_added_filters` shape changed.
    - Schema `gitlab_issue_updated_filters` shape changed.
    - Schema `gitlab_merge_request_closed_filters` shape changed.
    - Schema `gitlab_merge_request_merged_filters` shape changed.
    - Schema `gitlab_merge_request_opened_filters` shape changed.
    - Schema `gitlab_merge_request_updated_filters` shape changed.
    - Schema `gitlab_merge_request_ready_for_review_filters` shape changed.
    - Schema `gitlab_pipeline_failed_filters` shape changed.
    - Schema `gitlab_ref_created_filters` shape changed.
    - Schema `linear_issue_create_filters` shape changed.
    - Schema `linear_issue_label_added_filters` shape changed.
    - Schema `linear_issue_status_changed_filters` shape changed.
    - Schema `linear_issue_updated_filters` shape changed.
    - Schema `sentry_issue_created_filters` shape changed.
    - Schema `slack_message_reaction_added_filters` shape changed.
    - Schema `slack_message_sent_in_channel_filters` shape changed.
    - Schema `empty_trigger_filters` shape changed.
    - Schema `trigger_filters` shape changed.

### Features

* **api:** update SDK surface (68 changes) ([bef374d](https://github.com/tembo/tembo-rs/commit/bef374d0b75b0a0331e552d19da3ac184cbbc19f))


### Chores

* **api:** update generated SDK content ([a0643c3](https://github.com/tembo/tembo-rs/commit/a0643c36cfb267a22341df97cc4d4b38e1023f7d))

## [0.12.0](https://github.com/tembo/tembo-rs/compare/v0.11.0...v0.12.0) (2026-11-16)


### ⚠ BREAKING CHANGES

* **api:** Schema `trigger_filters` shape changed.

### Features

* **api:** update schema trigger_filters (+8 more changes) ([74bacc0](https://github.com/tembo/tembo-rs/commit/74bacc09dfa2de997274eaaa669ce995c543898d))


### Chores

* **api:** update generated SDK content ([5a9ef34](https://github.com/tembo/tembo-rs/commit/5a9ef346822b132c2db6bd4c9cbeb5ac51957a91))

## [0.11.0](https://github.com/tembo/tembo-rs/compare/v0.10.1...v0.11.0) (2026-11-11)


### ⚠ BREAKING CHANGES

* **api:** 3 breaking changes to the SDK surface.
    - Added required body field `roleId` to `organizations.members.create`.
    - Removed body field `role` from `organizations.members.create`.
    - Removed body field `role` from `organizations.members.update`.

### Features

* **api:** add operation organizations.roles.list (+10 more changes) ([f294966](https://github.com/tembo/tembo-rs/commit/f294966a43c1126d3c1baec437aeef62ecdca8b0))
* **api:** update SDK surface (6 changes) ([67e72fa](https://github.com/tembo/tembo-rs/commit/67e72fa92858d9d24f0e9704a1c6b01c813c91bd))

## [0.10.1](https://github.com/tembo/tembo-rs/compare/v0.10.0...v0.10.1) (2026-11-08)


### Chores

* **api:** update generated SDK content ([791d052](https://github.com/tembo/tembo-rs/commit/791d052c1fbf1138f2eb0c6c041752ca7f55110d))

## [0.10.0](https://github.com/tembo/tembo-rs/compare/v0.9.0...v0.10.0) (2026-11-06)


### ⚠ BREAKING CHANGES

* **api:** Removed optional property `session_event_data.isProgressUpdate`.

### Features

* **api:** update SDK surface (2 changes) ([de7ae1e](https://github.com/tembo/tembo-rs/commit/de7ae1eb76983fad6eb00a03b1e18ddf02e8d936))

## [0.9.0](https://github.com/tembo/tembo-rs/compare/v0.8.0...v0.9.0) (2026-11-06)


### ⚠ BREAKING CHANGES

* **api:** Schema `trigger_filters` shape changed.

### Features

* **api:** add operation sessions.import ([75aef76](https://github.com/tembo/tembo-rs/commit/75aef7622c0728b152a71bd1d5cc351deacc2d7f))
* **api:** update schema trigger_filters (+6 more changes) ([d401579](https://github.com/tembo/tembo-rs/commit/d401579bdd941efeaadfa5bc5cc9df6b7a6f6fa2))

## [0.8.0](https://github.com/tembo/tembo-rs/compare/v0.7.0...v0.8.0) (2026-11-05)


### Features

* **api:** update SDK surface (2 changes) ([b2ef088](https://github.com/tembo/tembo-rs/commit/b2ef088af77d564648ac16114910d7c78e479cdc))


### Bug Fixes

* resolve Scalar conflict for generator 0.38.0 and smoke test stack overflow ([06005ba](https://github.com/tembo/tembo-rs/commit/06005ba4941eac4abe28da0e5afc42e9783d447b))
* **tests:** raise test thread stack for generated smoke test ([17c9d98](https://github.com/tembo/tembo-rs/commit/17c9d98031ed47ae7621a2266e8f0868c1e6665b))

## [0.7.0](https://github.com/tembo/tembo-rs/compare/v0.6.0...v0.7.0) (2026-11-03)


### Features

* **api:** add 403 error response on agents.runs.create (+1 more change) ([7a9e059](https://github.com/tembo/tembo-rs/commit/7a9e059605a197a37eb35e50468d5f87234b2a4b))

## [0.6.0](https://github.com/tembo/tembo-rs/compare/v0.5.1...v0.6.0) (2026-10-29)


### Features

* **api:** add query param parentSessionId on sessions.list ([0a81dc8](https://github.com/tembo/tembo-rs/commit/0a81dc83615cd4362dd65ec2302f4c1606c3970b))

## [0.5.1](https://github.com/tembo/tembo-rs/compare/v0.5.0...v0.5.1) (2026-10-29)


### Chores

* **api:** update generated SDK content ([489a947](https://github.com/tembo/tembo-rs/commit/489a94757c2a00bd531f5d8bf696bb1f0af6c2bd))

## [0.5.0](https://github.com/tembo/tembo-rs/compare/v0.4.0...v0.5.0) (2026-10-28)


### ⚠ BREAKING CHANGES

* **api:** 3 breaking changes to the SDK surface.
    - Removed operation `organizations.subscriptions.reset` (`POST /v1/organizations/{organizationId}/subscriptions/reset`).
    - Removed operation `users.delete` (`DELETE /v1/users/{userId}`).
    - Removed operation `users.subscriptions.reset` (`POST /v1/users/{userId}/subscriptions/reset`).

### Features

* **api:** update SDK surface (10 changes) ([2dfaad6](https://github.com/tembo/tembo-rs/commit/2dfaad6c6bb8bd666fcf456b89ce890dd1f70f1f))
* **api:** update SDK surface (3 changes) ([cf4faea](https://github.com/tembo/tembo-rs/commit/cf4faeab1c3f3f3dc0d493f565e549825dde03a5))


### Bug Fixes

* **models:** allow clearing warmPoolSchedule, select resourceSettings variants ([d88c321](https://github.com/tembo/tembo-rs/commit/d88c321a1a32d697a56a227e88f0d2aad7b95de3))
* **models:** allow clearing warmPoolSchedule, select resourceSettings variants ([02d56d8](https://github.com/tembo/tembo-rs/commit/02d56d8c1fe3678e9724298d84b406f7c2383d28))

## [0.4.0](https://github.com/tembo/tembo-rs/compare/v0.3.0...v0.4.0) (2026-10-23)


### ⚠ BREAKING CHANGES

* **api:** Schema `agent_options_input` shape changed.

### Features

* **api:** update schema agent_options_input (+7 more changes) ([ded6917](https://github.com/tembo/tembo-rs/commit/ded69178d849bcbbd107d3a32803c5564ed58dd6))

## [0.3.0](https://github.com/tembo/tembo-rs/compare/v0.2.1...v0.3.0) (2026-10-21)


### Features

* **api:** add operation sessions.inputs.list (+3 more changes) ([aacd725](https://github.com/tembo/tembo-rs/commit/aacd7252b5d3edfded22f1f6f728c7e20416e7f5))
* **api:** update SDK surface (1 change) ([1a602e1](https://github.com/tembo/tembo-rs/commit/1a602e13e58672b05dc8af2659ed187670f045fa))

## [0.2.1](https://github.com/tembo/tembo-rs/compare/v0.2.0...v0.2.1) (2026-10-20)


### Chores

* **api:** regenerate SDK ([7d4120a](https://github.com/tembo/tembo-rs/commit/7d4120a2b8b74f7aaa68eb5d0da76ed7917a9f67))

## [0.2.0](https://github.com/tembo/tembo-rs/compare/v0.1.0...v0.2.0) (2026-10-19)


### Features

* **api:** add body field expiresAt on apiKeys.create (+7 more changes) ([40e9940](https://github.com/tembo/tembo-rs/commit/40e994010ca20fe0bb1b04b378c12c16bffab2db))
* **api:** add operation projects.duplicate (+4 more changes) ([df47091](https://github.com/tembo/tembo-rs/commit/df470918f14b1e279252d30485bbc9cd67bdd5ef))
* **api:** add query param range on insights.retrieve (+2 more changes) ([c2946e2](https://github.com/tembo/tembo-rs/commit/c2946e23b804f346ce25b63e1bdd0e027c7aa1c6))
* **api:** initial SDK generation ([41373fd](https://github.com/tembo/tembo-rs/commit/41373fd436c1ad6f070514ed245190107a07f1d5))
* **api:** update SDK surface (3 changes) ([64341c0](https://github.com/tembo/tembo-rs/commit/64341c0885049cfbc93f810a0ede9fb2d67ebffb))


### Bug Fixes

* **models:** allow module_inception for the models resource ([7effd3c](https://github.com/tembo/tembo-rs/commit/7effd3c3c5d483cf08c5b30ac23d8b85a56de3b6))
* **models:** allow module_inception for the models resource ([3866856](https://github.com/tembo/tembo-rs/commit/3866856a0008af0eed3c3f02377842d864f8a281))

## Changelog

All notable changes to `tembo-rs` are documented here. Release
tooling appends a section per released version below.

## Unreleased

- Initial generation of the `tembo-rs` SDK.
- Response-only models are marked `#[non_exhaustive]`, so new response
  fields can be added in future versions without a breaking release;
  request models stay literally constructible.
