# Tembo SDK Rust API

Complete reference of every operation, grouped by resource. See [the README](./README.md) for usage and configuration.

## Contents

- [`ApiKeys`](#apikeys)
  - [List API keys](#list-api-keys)
  - [Create an API key](#create-an-api-key)
  - [Retrieve an API key](#retrieve-an-api-key)
  - [Update an API key](#update-an-api-key)
  - [Delete an API key](#delete-an-api-key)
- [`Skills`](#skills)
  - [List skills](#list-skills)
  - [Create a skill](#create-a-skill)
  - [Retrieve a skill](#retrieve-a-skill)
  - [Update a skill](#update-a-skill)
  - [Delete a skill](#delete-a-skill)
  - [`Skills Marketplace`](#skills-marketplace)
    - [List marketplace skills](#list-marketplace-skills)
    - [Retrieve a marketplace skill](#retrieve-a-marketplace-skill)
  - [`Skills Shares`](#skills-shares)
    - [List shares](#list-shares)
    - [Share](#share)
    - [Remove a share](#remove-a-share)
- [`Insights`](#insights)
  - [Retrieve insights](#retrieve-insights)
  - [Update insights](#update-insights)
  - [List insight members](#list-insight-members)
  - [List insight repositories](#list-insight-repositories)
  - [List team usage insights](#list-team-usage-insights)
- [`AuditLogs`](#auditlogs)
  - [List organization audit logs](#list-organization-audit-logs)
  - [List audit log filter options](#list-audit-log-filter-options)
- [`Organizations`](#organizations)
  - [Create an organization](#create-an-organization)
  - [Retrieve an organization](#retrieve-an-organization)
  - [Update an organization](#update-an-organization)
  - [Delete an organization](#delete-an-organization)
  - [`Organizations Members`](#organizations-members)
    - [List organization members](#list-organization-members)
    - [Create an organization member](#create-an-organization-member)
    - [Retrieve an organization member](#retrieve-an-organization-member)
    - [Update an organization member](#update-an-organization-member)
    - [Remove an organization member](#remove-an-organization-member)
  - [`Organizations Roles`](#organizations-roles)
    - [List organization roles](#list-organization-roles)
    - [Create a organization role](#create-a-organization-role)
    - [Retrieve an organization role](#retrieve-an-organization-role)
    - [Update a organization role](#update-a-organization-role)
    - [Archive a role with an explicit replacement](#archive-a-role-with-an-explicit-replacement)
  - [`Organizations Teams`](#organizations-teams)
    - [List teams](#list-teams)
    - [Create a team](#create-a-team)
    - [Retrieve a team](#retrieve-a-team)
    - [Rename a team or change its icon](#rename-a-team-or-change-its-icon)
    - [Delete a team, its memberships and its shares](#delete-a-team-its-memberships-and-its-shares)
    - [Add a member to a team](#add-a-member-to-a-team)
    - [Remove a member from a team](#remove-a-member-from-a-team)
  - [`Organizations Secrets`](#organizations-secrets)
    - [List organization secrets](#list-organization-secrets)
    - [Create an organization secret](#create-an-organization-secret)
    - [Retrieve an organization secret](#retrieve-an-organization-secret)
    - [Update an organization secret](#update-an-organization-secret)
    - [Delete an organization secret](#delete-an-organization-secret)
    - [`Organizations Secrets Shares`](#organizations-secrets-shares)
      - [List shares](#list-shares-1)
      - [Share](#share-1)
      - [Remove a share](#remove-a-share-1)
  - [`Organizations Settings`](#organizations-settings)
    - [Retrieve organization settings](#retrieve-organization-settings)
    - [Update organization settings](#update-organization-settings)
    - [Validate organization provider credentials](#validate-organization-provider-credentials)
  - [`Organizations Subscriptions`](#organizations-subscriptions)
    - [Retrieve organization subscriptions](#retrieve-organization-subscriptions)
- [`McpConnections`](#mcpconnections)
  - [List MCP connections](#list-mcp-connections)
  - [Create an MCP connection](#create-an-mcp-connection)
  - [Retrieve an MCP connection](#retrieve-an-mcp-connection)
  - [Update an MCP connection](#update-an-mcp-connection)
  - [Delete an MCP connection](#delete-an-mcp-connection)
  - [Authorize an MCP connection](#authorize-an-mcp-connection)
  - [Test an MCP connection](#test-an-mcp-connection)
  - [`McpConnections Shares`](#mcpconnections-shares)
    - [List shares](#list-shares-2)
    - [Share](#share-2)
    - [Remove a share](#remove-a-share-2)
- [`Memories`](#memories)
  - [List memories](#list-memories)
  - [Create a memory](#create-a-memory)
  - [Retrieve a memory](#retrieve-a-memory)
  - [Update a memory](#update-a-memory)
  - [Delete a memory](#delete-a-memory)
- [`Artifacts`](#artifacts)
  - [List artifacts](#list-artifacts)
  - [Create an artifact](#create-an-artifact)
  - [Retrieve an artifact](#retrieve-an-artifact)
  - [Retrieve a signed asset URL](#retrieve-a-signed-asset-url)
  - [Delete an artifact](#delete-an-artifact)
  - [List file outputs shared with a team](#list-file-outputs-shared-with-a-team)
  - [Read a shared file output](#read-a-shared-file-output)
  - [Download a shared file output](#download-a-shared-file-output)
  - [Prepare a browser attachment download](#prepare-a-browser-attachment-download)
  - [`Artifacts Shares`](#artifacts-shares)
    - [List shares](#list-shares-3)
    - [Share](#share-3)
    - [Remove a share](#remove-a-share-3)
  - [`Artifacts Comments`](#artifacts-comments)
    - [List file output comments](#list-file-output-comments)
    - [Comment on a file output](#comment-on-a-file-output)
    - [Resolve or reopen a file output comment](#resolve-or-reopen-a-file-output-comment)
- [`Messages`](#messages)
  - [List messages](#list-messages)
  - [Create a message](#create-a-message)
  - [Retrieve a message](#retrieve-a-message)
  - [Update a message](#update-a-message)
  - [Delete a message](#delete-a-message)
- [`Models`](#models)
  - [List models](#list-models)
  - [Update a model](#update-a-model)
  - [`Models Shares`](#models-shares)
    - [List shares](#list-shares-4)
    - [Share](#share-4)
    - [Remove a share](#remove-a-share-4)
- [`Runtimes`](#runtimes)
  - [List runtimes](#list-runtimes)
- [`Users`](#users)
  - [Retrieve the current user](#retrieve-the-current-user)
  - [Retrieve a user](#retrieve-a-user)
  - [`Users Settings`](#users-settings)
    - [Retrieve user settings](#retrieve-user-settings)
    - [Update user settings](#update-user-settings)
  - [`Users ConnectedAccounts`](#users-connectedaccounts)
    - [List user connected accounts](#list-user-connected-accounts)
    - [Retrieve a user connected account](#retrieve-a-user-connected-account)
  - [`Users Subscriptions`](#users-subscriptions)
    - [Retrieve user subscriptions](#retrieve-user-subscriptions)
  - [`Users EnvironmentVariables`](#users-environmentvariables)
    - [List personal environment variables](#list-personal-environment-variables)
    - [Create a personal environment variable](#create-a-personal-environment-variable)
    - [Delete a personal environment variable](#delete-a-personal-environment-variable)
  - [`Users ProfilePicture`](#users-profilepicture)
    - [Retrieve a user profile picture](#retrieve-a-user-profile-picture)
    - [Update your profile picture](#update-your-profile-picture)
    - [Delete your profile picture](#delete-your-profile-picture)
- [`Sessions`](#sessions)
  - [List sessions](#list-sessions)
  - [Create a session](#create-a-session)
  - [Retrieve a session](#retrieve-a-session)
  - [Update a session](#update-a-session)
  - [Delete a session](#delete-a-session)
  - [Fork a session](#fork-a-session)
  - [Import a chat as a session](#import-a-chat-as-a-session)
  - [Stop a session](#stop-a-session)
  - [List session events](#list-session-events)
  - [Wait for a session](#wait-for-a-session)
  - [`Sessions Sources`](#sessions-sources)
    - [List session sources](#list-session-sources)
    - [Retrieve a session source](#retrieve-a-session-source)
  - [`Sessions Diffs`](#sessions-diffs)
    - [List session diffs](#list-session-diffs)
    - [Retrieve a session diff](#retrieve-a-session-diff)
  - [`Sessions Inputs`](#sessions-inputs)
    - [List session inputs](#list-session-inputs)
    - [Update a session input](#update-a-session-input)
  - [`Sessions Queue`](#sessions-queue)
    - [Update a session queue](#update-a-session-queue)
  - [`Sessions Commands`](#sessions-commands)
    - [List session commands](#list-session-commands)
  - [`Sessions Shares`](#sessions-shares)
    - [List shares](#list-shares-5)
    - [Share](#share-5)
    - [Remove a share](#remove-a-share-5)
- [`Projects`](#projects)
  - [Update project defaults](#update-project-defaults)
  - [Retrieve project defaults](#retrieve-project-defaults)
  - [List projects](#list-projects)
  - [Create a project](#create-a-project)
  - [Retrieve a project](#retrieve-a-project)
  - [Update a project](#update-a-project)
  - [Delete a project](#delete-a-project)
  - [Duplicate a project](#duplicate-a-project)
  - [`Projects EnvironmentVariables`](#projects-environmentvariables)
    - [List project environment variables](#list-project-environment-variables)
    - [Create project environment variables](#create-project-environment-variables)
    - [Delete a project environment variable](#delete-a-project-environment-variable)
  - [`Projects Snapshots`](#projects-snapshots)
    - [List project snapshots](#list-project-snapshots)
    - [Retrieve a project snapshot](#retrieve-a-project-snapshot)
    - [Update a project snapshot](#update-a-project-snapshot)
    - [Delete a project snapshot](#delete-a-project-snapshot)
  - [`Projects Builds`](#projects-builds)
    - [List project builds](#list-project-builds)
    - [Create a project build](#create-a-project-build)
    - [Retrieve a project build](#retrieve-a-project-build)
    - [Cancel a project build](#cancel-a-project-build)
  - [`Projects Schedules`](#projects-schedules)
    - [List project schedules](#list-project-schedules)
    - [Create a project schedule](#create-a-project-schedule)
    - [Retrieve a project schedule](#retrieve-a-project-schedule)
    - [Update a project schedule](#update-a-project-schedule)
    - [Delete a project schedule](#delete-a-project-schedule)
  - [`Projects Shares`](#projects-shares)
    - [List shares](#list-shares-6)
    - [Share](#share-6)
    - [Remove a share](#remove-a-share-6)
- [`Pins`](#pins)
  - [List pins](#list-pins)
  - [Create a pin](#create-a-pin)
  - [Update a pin](#update-a-pin)
  - [Delete a pin](#delete-a-pin)
- [`PullRequests`](#pullrequests)
  - [List pull requests](#list-pull-requests)
  - [Retrieve a pull request](#retrieve-a-pull-request)
- [`Automations`](#automations)
  - [List automations](#list-automations)
  - [Create an automation](#create-an-automation)
  - [Retrieve an automation](#retrieve-an-automation)
  - [Update an automation](#update-an-automation)
  - [Delete an automation](#delete-an-automation)
  - [`Automations Templates`](#automations-templates)
    - [List automation templates](#list-automation-templates)
    - [Retrieve an automation template](#retrieve-an-automation-template)
  - [`Automations Schedules`](#automations-schedules)
    - [List automation schedules](#list-automation-schedules)
    - [Create an automation schedule](#create-an-automation-schedule)
    - [Retrieve an automation schedule](#retrieve-an-automation-schedule)
    - [Update an automation schedule](#update-an-automation-schedule)
    - [Delete an automation schedule](#delete-an-automation-schedule)
  - [`Automations Triggers`](#automations-triggers)
    - [List automation triggers](#list-automation-triggers)
    - [Create an automation trigger](#create-an-automation-trigger)
    - [Retrieve an automation trigger](#retrieve-an-automation-trigger)
    - [Update an automation trigger](#update-an-automation-trigger)
    - [Delete an automation trigger](#delete-an-automation-trigger)
  - [`Automations Runs`](#automations-runs)
    - [List automation runs](#list-automation-runs)
    - [Create an automation run](#create-an-automation-run)
    - [Retrieve an automation run](#retrieve-an-automation-run)
  - [`Automations ContentRevisions`](#automations-contentrevisions)
    - [List automation instruction revisions](#list-automation-instruction-revisions)
    - [Retrieve an automation instruction revision](#retrieve-an-automation-instruction-revision)
    - [Restore automation instructions](#restore-automation-instructions)
  - [`Automations Shares`](#automations-shares)
    - [List shares](#list-shares-7)
    - [Share](#share-7)
    - [Remove a share](#remove-a-share-7)
- [`Repositories`](#repositories)
  - [List repositories](#list-repositories)
  - [Retrieve a repository](#retrieve-a-repository)
  - [Update a repository](#update-a-repository)
- [`Integrations`](#integrations)
  - [List integrations](#list-integrations)
  - [Create an integration](#create-an-integration)
  - [Retrieve an integration](#retrieve-an-integration)
  - [Update an integration](#update-an-integration)
  - [Delete an integration](#delete-an-integration)
  - [Authorize an integration](#authorize-an-integration)
  - [Test an integration](#test-an-integration)
  - [Sync an integration](#sync-an-integration)
  - [Sync eligible integrations](#sync-eligible-integrations)
  - [Retrieve integration sync status](#retrieve-integration-sync-status)
  - [Retrieve an integration rate limit](#retrieve-an-integration-rate-limit)
  - [List Sentry environments](#list-sentry-environments)
  - [List Slack channels](#list-slack-channels)
  - [`Integrations Providers`](#integrations-providers)
    - [List integration providers](#list-integration-providers)
    - [Discover Snyk organizations](#discover-snyk-organizations)
  - [`Integrations Triggers`](#integrations-triggers)
    - [List integration triggers](#list-integration-triggers)
    - [Retrieve an integration trigger](#retrieve-an-integration-trigger)
    - [List integration trigger filter options](#list-integration-trigger-filter-options)
  - [`Integrations Shares`](#integrations-shares)
    - [List shares](#list-shares-8)
    - [Share](#share-8)
    - [Remove a share](#remove-a-share-8)
- [`Billing`](#billing)
  - [Retrieve billing](#retrieve-billing)
  - [List billing usage](#list-billing-usage)
- [`Budgets`](#budgets)
  - [List budgets](#list-budgets)
  - [Create a budget](#create-a-budget)
  - [Read a budget with current usage](#read-a-budget-with-current-usage)
  - [Update a budget](#update-a-budget)
  - [Delete a budget](#delete-a-budget)
- [`Folders`](#folders)
  - [List folders](#list-folders)
  - [Create a folder](#create-a-folder)
  - [Update a folder](#update-a-folder)
  - [Delete a folder](#delete-a-folder)
- [`Live`](#live)
  - [Authorize a live connection](#authorize-a-live-connection)
  - [Live resource subscriptions](#live-resource-subscriptions)
- [`Bots`](#bots)
  - [List Bots](#list-bots)
  - [Create a Bot](#create-a-bot)
  - [Retrieve a Bot](#retrieve-a-bot)
  - [Change a Bot's instructions, name, avatar, model, effort or fast mode](#change-a-bots-instructions-name-avatar-model-effort-or-fast-mode)
  - [Delete a Bot](#delete-a-bot)
  - [Stop a Bot's current turn](#stop-a-bots-current-turn)
  - [Draft a Bot from a session](#draft-a-bot-from-a-session)
  - [Resume a Bot's stopped turn](#resume-a-bots-stopped-turn)
  - [`Bots Models`](#bots-models)
    - [List available Bot models](#list-available-bot-models)
  - [`Bots Messages`](#bots-messages)
    - [List Bot messages](#list-bot-messages)
    - [Send a message to a Bot](#send-a-message-to-a-bot)
  - [`Bots Exchanges`](#bots-exchanges)
    - [Read the message history with another Bot](#read-the-message-history-with-another-bot)
  - [`Bots Routines`](#bots-routines)
    - [List Bot routines](#list-bot-routines)
    - [Create a routine for a Bot](#create-a-routine-for-a-bot)
    - [Pause or resume a Bot routine](#pause-or-resume-a-bot-routine)
    - [Delete a Bot routine](#delete-a-bot-routine)
  - [`Bots Icon`](#bots-icon)
    - [Retrieve a short-lived URL for a Bot's profile image](#retrieve-a-short-lived-url-for-a-bots-profile-image)
    - [Upload or replace a Bot's profile image](#upload-or-replace-a-bots-profile-image)
    - [Remove a Bot's profile image](#remove-a-bots-profile-image)
  - [`Bots Shares`](#bots-shares)
    - [List shares](#list-shares-9)
    - [Share](#share-9)
    - [Remove a share](#remove-a-share-9)
  - [`Bots McpServers`](#bots-mcpservers)
    - [List a Bot's MCP servers and whether it can use each](#list-a-bots-mcp-servers-and-whether-it-can-use-each)
    - [Remove one of the MCP servers a Bot can use](#remove-one-of-the-mcp-servers-a-bot-can-use)
    - [`Bots McpServers Tools`](#bots-mcpservers-tools)
      - [List the tools one of a Bot's MCP servers gives it](#list-the-tools-one-of-a-bots-mcp-servers-gives-it)
  - [`Bots McpRequests`](#bots-mcprequests)
    - [List a Bot's requests to enable or install MCP servers](#list-a-bots-requests-to-enable-or-install-mcp-servers)
    - [Enable the workspace MCP server a Bot asked for](#enable-the-workspace-mcp-server-a-bot-asked-for)
    - [Remove the MCP server a Bot asked to stop using](#remove-the-mcp-server-a-bot-asked-to-stop-using)
    - [Install the MCP server a Bot asked for: returns where to sign in with OAuth, or connects it with an API key](#install-the-mcp-server-a-bot-asked-for-returns-where-to-sign-in-with-oauth-or-connects-it-with-an-api-key)
    - [Turn down the MCP server a Bot asked for](#turn-down-the-mcp-server-a-bot-asked-for)
  - [`Bots Slack`](#bots-slack)
    - [Whether a Bot has its own Slack app, and whether it can get one](#whether-a-bot-has-its-own-slack-app-and-whether-it-can-get-one)
    - [Create a Bot's own Slack app, or reuse it, and return where to install it](#create-a-bots-own-slack-app-or-reuse-it-and-return-where-to-install-it)
    - [Delete a Bot's own Slack app](#delete-a-bots-own-slack-app)
    - [Connect a Slack app configuration token, so the workspace's Bots can get their own Slack apps](#connect-a-slack-app-configuration-token-so-the-workspaces-bots-can-get-their-own-slack-apps)
    - [Finish installing a Bot's own Slack app, from the page Slack returns to, as the member who started it](#finish-installing-a-bots-own-slack-app-from-the-page-slack-returns-to-as-the-member-who-started-it)
  - [`Bots Templates`](#bots-templates)
    - [List Bot templates](#list-bot-templates)
    - [Retrieve a Bot template](#retrieve-a-bot-template)

## Setup

```rust
use tembo_rs::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Tembo::from_env()?;

    // ... the samples below go here

    Ok(())
}
```

## `ApiKeys`

### List API keys

List active API keys for the current organization.

| Direction | Type |
| --- | --- |
| Response | [`ApiKeysListResponse`](./src/models/api_keys.rs) |

```rust
let response = client.api_keys().list().send().await?;
```

### Create an API key

Create an API key for the current organization. Optionally set `expiresAt` to a future timestamp after which the key stops authenticating requests. The complete token is returned only by this operation.

| Direction | Type |
| --- | --- |
| Request | [`ApiKeysCreateBody`](./src/models/api_keys.rs) |
| Response | [`ApiKeysCreateResponse`](./src/models/api_keys.rs) |

```rust
let response = client.api_keys().create().send().await?;
```

### Retrieve an API key

Retrieve an active API key without exposing its complete token.

| Direction | Type |
| --- | --- |
| Response | [`ApiKeysRetrieveResponse`](./src/models/api_keys.rs) |

```rust
let response = client
    .api_keys()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update an API key

Rename an active API key.

| Direction | Type |
| --- | --- |
| Request | [`ApiKeysUpdateBody`](./src/models/api_keys.rs) |
| Response | [`ApiKeysUpdateResponse`](./src/models/api_keys.rs) |

```rust
let response = client
    .api_keys()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        ApiKeysUpdateBody::new("x".to_string()),
    )
    .send()
    .await?;
```

### Delete an API key

Revoke an active API key so it can no longer authenticate requests.

| Direction | Type |
| --- | --- |
| Response | [`ApiKeysDeleteResponse`](./src/models/api_keys.rs) |

```rust
let response = client
    .api_keys()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `Skills`

### List skills

List organization skills or skills checked into a repository.

| Direction | Type |
| --- | --- |
| Response | [`SkillsListResponse`](./src/models/skills.rs) |

```rust
let response = client.skills().list().send().await?;
```

### Create a skill

Create an organization skill with its files.

| Direction | Type |
| --- | --- |
| Request | [`SkillsCreateBody`](./src/models/skills.rs) |
| Response | [`SkillsCreateResponse`](./src/models/skills.rs) |

```rust
let response = client
    .skills()
    .create(SkillsCreateBody::new(
        "".to_string(),
        "x".to_string(),
        vec![SkillsCreateBodyFile::new("".to_string(), "x".to_string())],
    ))
    .send()
    .await?;
```

### Retrieve a skill

Retrieve an organization skill and all of its files.

| Direction | Type |
| --- | --- |
| Response | [`SkillsRetrieveResponse`](./src/models/skills.rs) |

```rust
let response = client
    .skills()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update a skill

Update an organization skill. When files are provided, they replace the complete file set.

| Direction | Type |
| --- | --- |
| Request | [`SkillsUpdateBody`](./src/models/skills.rs) |
| Response | [`SkillsUpdateResponse`](./src/models/skills.rs) |

```rust
let response = client
    .skills()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Delete a skill

Delete an organization skill.

| Direction | Type |
| --- | --- |
| Response | [`SkillsDeleteResponse`](./src/models/skills.rs) |

```rust
let response = client
    .skills()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Skills Marketplace`

#### List marketplace skills

List popular marketplace skills or search the catalog. Results have no continuation cursor.

| Direction | Type |
| --- | --- |
| Response | [`MarketplaceListResponse`](./src/models/marketplace.rs) |

```rust
let response = client.skills().marketplace().list().send().await?;
```

#### Retrieve a marketplace skill

Retrieve the files and content hash for a marketplace skill. This does not install the skill.

| Direction | Type |
| --- | --- |
| Response | [`MarketplaceRetrieveResponse`](./src/models/marketplace.rs) |

```rust
let response = client
    .skills()
    .marketplace()
    .retrieve("example", serde_json::json!(null))
    .send()
    .await?;
```

### `Skills Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse`](./src/models/skills_shares.rs) |

```rust
let response = client.skills().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody`](./src/models/skills_shares.rs) |
| Response | [`SharesCreateResponse`](./src/models/skills_shares.rs) |

```rust
let response = client
    .skills()
    .shares()
    .create(
        "example",
        SharesCreateBody::SharesCreateBodyVariant1(SharesCreateBodyVariant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse`](./src/models/skills_shares.rs) |

```rust
let response = client.skills().shares().delete("example", "example").send().await?;
```

## `Insights`

### Retrieve insights

Retrieve pull request contribution insights and their collection status for the current organization.

| Direction | Type |
| --- | --- |
| Response | [`InsightsRetrieveResponse`](./src/models/insights.rs) |

```rust
let response = client.insights().retrieve().send().await?;
```

### Update insights

Enable or disable pull request insight collection. Enabling starts the initial refresh when needed.

| Direction | Type |
| --- | --- |
| Request | [`InsightsUpdateBody`](./src/models/insights.rs) |
| Response | [`InsightsUpdateResponse`](./src/models/insights.rs) |

```rust
let response = client.insights().update(InsightsUpdateBody::new(false)).send().await?;
```

### List insight members

List organization members included in pull request insights.

| Direction | Type |
| --- | --- |
| Response | [`InsightsListMembersResponse`](./src/models/insights.rs) |

```rust
let response = client.insights().list_members().send().await?;
```

### List insight repositories

List repositories included in pull request insights for the current organization.

| Direction | Type |
| --- | --- |
| Response | [`InsightsListRepositoriesResponse`](./src/models/insights.rs) |

```rust
let response = client.insights().list_repositories().send().await?;
```

### List team usage insights

Compare sessions, turns, tokens, Tembo pull requests, and model cost by current active team membership. Team totals can overlap.

| Direction | Type |
| --- | --- |
| Response | [`InsightsListTeamsResponse`](./src/models/insights.rs) |

```rust
let response = client.insights().list_teams().send().await?;
```

## `AuditLogs`

### List organization audit logs

Read retained mutation history for the authenticated organization. Requires organization:audit_log:read.

| Direction | Type |
| --- | --- |
| Response | [`AuditLogsListResponse`](./src/models/audit_logs.rs) |

```rust
let response = client.audit_logs().list().send().await?;
```

### List audit log filter options

Resource and operation pairs recorded for the authenticated organization. Requires organization:audit_log:read.

| Direction | Type |
| --- | --- |
| Response | [`AuditLogsListFiltersResponse`](./src/models/audit_logs.rs) |

```rust
let response = client.audit_logs().list_filters().send().await?;
```

## `Organizations`

### Create an organization

Create an organization and make the authenticated user its administrator.

| Direction | Type |
| --- | --- |
| Request | [`OrganizationsCreateBody`](./src/models/organizations.rs) |
| Response | [`OrganizationsCreateResponse`](./src/models/organizations.rs) |

```rust
let response = client
    .organizations()
    .create(OrganizationsCreateBody::new("x".to_string()))
    .send()
    .await?;
```

### Retrieve an organization

Return self membership and workspace eligibility; include the full profile with organization read permission.

| Direction | Type |
| --- | --- |
| Response | [`OrganizationsRetrieveResponse`](./src/models/organizations.rs) |

```rust
let response = client.organizations().retrieve("example").send().await?;
```

### Update an organization

Update organization profile fields or onboarding state.

| Direction | Type |
| --- | --- |
| Request | [`OrganizationsUpdateBody`](./src/models/organizations.rs) |
| Response | [`OrganizationsUpdateResponse`](./src/models/organizations.rs) |

```rust
let response = client
    .organizations()
    .update("example", OrganizationsUpdateBody::new())
    .send()
    .await?;
```

### Delete an organization

Delete the organization from the identity provider and Tembo.

| Direction | Type |
| --- | --- |
| Response | [`OrganizationsDeleteResponse`](./src/models/organizations.rs) |

```rust
let response = client.organizations().delete("example").send().await?;
```

### `Organizations Members`

#### List organization members

List active members or pending invitations with cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`MembersListResponse`](./src/models/members.rs) |

```rust
let response = client.organizations().members().list("example").send().await?;
```

#### Create an organization member

Invite or add a user to an organization with a role.

| Direction | Type |
| --- | --- |
| Request | [`MembersCreateBody`](./src/models/members.rs) |
| Response | [`MembersCreateResponse`](./src/models/members.rs) |

```rust
let response = client
    .organizations()
    .members()
    .create(
        "example",
        MembersCreateBody::new("user@example.com".to_string(), "x".to_string()),
    )
    .send()
    .await?;
```

#### Retrieve an organization member

Retrieve an active member or pending member invitation.

| Direction | Type |
| --- | --- |
| Response | [`MembersRetrieveResponse`](./src/models/members.rs) |

```rust
let response = client
    .organizations()
    .members()
    .retrieve("example", "example")
    .send()
    .await?;
```

#### Update an organization member

Update an organization member role.

| Direction | Type |
| --- | --- |
| Request | [`MembersUpdateBody`](./src/models/members.rs) |
| Response | [`MembersUpdateResponse`](./src/models/members.rs) |

```rust
let response = client
    .organizations()
    .members()
    .update("example", "example")
    .send()
    .await?;
```

#### Remove an organization member

Remove an active member or revoke a pending invitation. Pass `me` as the member ID to leave the organization.

| Direction | Type |
| --- | --- |
| Response | [`MembersDeleteResponse`](./src/models/members.rs) |

```rust
let response = client
    .organizations()
    .members()
    .delete("example", "example")
    .send()
    .await?;
```

### `Organizations Roles`

#### List organization roles

| Direction | Type |
| --- | --- |
| Response | [`Vec<RolesListResponse>`](./src/models/roles.rs) |

```rust
let response = client.organizations().roles().list("example").send().await?;
```

#### Create a organization role

| Direction | Type |
| --- | --- |
| Request | [`RolesCreateBody`](./src/models/roles.rs) |
| Response | [`RolesCreateResponse`](./src/models/roles.rs) |

```rust
let response = client
    .organizations()
    .roles()
    .create(
        "example",
        RolesCreateBody::new(
            "x".to_string(),
            vec![RolesCreateBodyPermission::OrganizationAuditLogRead],
        ),
    )
    .send()
    .await?;
```

#### Retrieve an organization role

| Direction | Type |
| --- | --- |
| Response | [`RolesRetrieveResponse`](./src/models/roles.rs) |

```rust
let response = client
    .organizations()
    .roles()
    .retrieve("example", "example")
    .send()
    .await?;
```

#### Update a organization role

| Direction | Type |
| --- | --- |
| Request | [`RolesUpdateBody`](./src/models/roles.rs) |
| Response | [`RolesUpdateResponse`](./src/models/roles.rs) |

```rust
let response = client
    .organizations()
    .roles()
    .update("example", "example")
    .send()
    .await?;
```

#### Archive a role with an explicit replacement

| Direction | Type |
| --- | --- |
| Request | [`RolesDeleteBody`](./src/models/roles.rs) |
| Response | [`RolesDeleteResponse`](./src/models/roles.rs) |

```rust
let response = client
    .organizations()
    .roles()
    .delete("example", "example", RolesDeleteBody::new("x".to_string()))
    .send()
    .await?;
```

### `Organizations Teams`

#### List teams

| Direction | Type |
| --- | --- |
| Response | [`TeamsListResponse`](./src/models/teams.rs) |

```rust
let response = client.organizations().teams().list("example").send().await?;
```

#### Create a team

| Direction | Type |
| --- | --- |
| Request | [`TeamsCreateBody`](./src/models/teams.rs) |
| Response | [`TeamsCreateResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .create("example", TeamsCreateBody::new("x".to_string()))
    .send()
    .await?;
```

#### Retrieve a team

| Direction | Type |
| --- | --- |
| Response | [`TeamsRetrieveResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .retrieve("example", "example")
    .send()
    .await?;
```

#### Rename a team or change its icon

| Direction | Type |
| --- | --- |
| Request | [`TeamsUpdateBody`](./src/models/teams.rs) |
| Response | [`TeamsUpdateResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .update("example", "example")
    .send()
    .await?;
```

#### Delete a team, its memberships and its shares

| Direction | Type |
| --- | --- |
| Response | [`TeamsDeleteResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .delete("example", "example")
    .send()
    .await?;
```

#### Add a member to a team

| Direction | Type |
| --- | --- |
| Request | [`TeamsAddMemberBody`](./src/models/teams.rs) |
| Response | [`TeamsAddMemberResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .add_member("example", "example", TeamsAddMemberBody::new("x".to_string()))
    .send()
    .await?;
```

#### Remove a member from a team

| Direction | Type |
| --- | --- |
| Response | [`TeamsRemoveMemberResponse`](./src/models/teams.rs) |

```rust
let response = client
    .organizations()
    .teams()
    .remove_member("example", "example", "example")
    .send()
    .await?;
```

### `Organizations Secrets`

#### List organization secrets

List redacted organization secret summaries with cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`SecretsListResponse`](./src/models/secrets.rs) |

```rust
let response = client.organizations().secrets().list("example").send().await?;
```

#### Create an organization secret

Create an encrypted organization secret.

| Direction | Type |
| --- | --- |
| Request | [`SecretsCreateBody`](./src/models/secrets.rs) |
| Response | [`SecretsCreateResponse`](./src/models/secrets.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .create("example", SecretsCreateBody::new("x".to_string(), "x".to_string()))
    .send()
    .await?;
```

#### Retrieve an organization secret

Retrieve a redacted organization secret summary.

| Direction | Type |
| --- | --- |
| Response | [`SecretsRetrieveResponse`](./src/models/secrets.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .retrieve("example", "7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Update an organization secret

Update a secret name, encrypted value, or both.

| Direction | Type |
| --- | --- |
| Request | [`SecretsUpdateBody`](./src/models/secrets.rs) |
| Response | [`SecretsUpdateResponse`](./src/models/secrets.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .update(
        "example",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        SecretsUpdateBody::new(),
    )
    .send()
    .await?;
```

#### Delete an organization secret

Delete an organization secret.

| Direction | Type |
| --- | --- |
| Response | [`SecretsDeleteResponse`](./src/models/secrets.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .delete("example", "7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### `Organizations Secrets Shares`

##### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse2`](./src/models/organizations_secrets_shares.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .shares()
    .list("example", "example")
    .send()
    .await?;
```

##### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody2`](./src/models/organizations_secrets_shares.rs) |
| Response | [`SharesCreateResponse2`](./src/models/organizations_secrets_shares.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .shares()
    .create(
        "example",
        "example",
        SharesCreateBody2::SharesCreateBody2Variant1(SharesCreateBody2Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

##### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse2`](./src/models/organizations_secrets_shares.rs) |

```rust
let response = client
    .organizations()
    .secrets()
    .shares()
    .delete("example", "example", "example")
    .send()
    .await?;
```

### `Organizations Settings`

#### Retrieve organization settings

Retrieve effective organization settings, including defaults for settings that have not been configured.

| Direction | Type |
| --- | --- |
| Response | [`SettingsRetrieveResponse`](./src/models/organizations_settings.rs) |

```rust
let response = client.organizations().settings().retrieve("example").send().await?;
```

#### Update organization settings

Configure organization defaults for agent/model, VM size and keep-alive; inference credentials and subscription fallback; agent prompts and commit/PR instructions; bot feedback, signing, reports, and insights. Only supplied settings are changed.

| Direction | Type |
| --- | --- |
| Request | [`SettingsUpdateBody`](./src/models/organizations_settings.rs) |
| Response | [`SettingsUpdateResponse`](./src/models/organizations_settings.rs) |

```rust
let response = client
    .organizations()
    .settings()
    .update("example", SettingsUpdateBody::new())
    .send()
    .await?;
```

#### Validate organization provider credentials

Validate supplied or stored inference provider credentials for an organization without returning them. The provider must be available on the organization’s plan.

| Direction | Type |
| --- | --- |
| Request | [`SettingsValidateCredentialsBody`](./src/models/organizations_settings.rs) |
| Response | [`SettingsValidateCredentialsResponse`](./src/models/organizations_settings.rs) |

```rust
let response = client
    .organizations()
    .settings()
    .validate_credentials(
        "example",
        SettingsValidateCredentialsBody::SettingsValidateCredentialsBodyVariant1(
            SettingsValidateCredentialsBodyVariant1::new("anthropic".to_string(), "".to_string()),
        ),
    )
    .send()
    .await?;
```

### `Organizations Subscriptions`

#### Retrieve organization subscriptions

Retrieve connection statuses and available ChatGPT and Claude usage. Provider usage errors are reported without failing the response.

| Direction | Type |
| --- | --- |
| Response | [`SubscriptionsRetrieveResponse`](./src/models/organizations_subscriptions.rs) |

```rust
let response = client
    .organizations()
    .subscriptions()
    .retrieve("example")
    .send()
    .await?;
```

## `McpConnections`

### List MCP connections

List MCP connections for the current organization with cursor pagination and optional search by name or URL. Command arguments, headers, and environment configuration are omitted.

| Direction | Type |
| --- | --- |
| Response | [`McpConnectionsListResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client.mcp_connections().list().send().await?;
```

### Create an MCP connection

Create a new stdio or Streamable HTTP MCP connection. Remote connections support OAuth, Client Credentials (M2M), static headers, or Google ID tokens (self-hosted) and begin authorization when required; stdio commands are stored but never executed by this API.

| Direction | Type |
| --- | --- |
| Request | [`McpConnectionsCreateBody`](./src/models/mcp_connections.rs) |
| Response | [`McpConnectionsCreateResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .create(McpConnectionsCreateBody::McpConnectionsCreateBodyVariant1(
        McpConnectionsCreateBodyVariant1::new("x".to_string(), "x".to_string(), "stdio".to_string()),
    ))
    .send()
    .await?;
```

### Retrieve an MCP connection

Retrieve MCP connection configuration and authentication details. Stored header values, environment values, OAuth tokens, and client secrets are never returned.

| Direction | Type |
| --- | --- |
| Response | [`McpConnectionsRetrieveResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update an MCP connection

Update MCP configuration, including OAuth, Client Credentials (M2M), static-header, or Google ID token authentication. Supplied headers merge by key only for unchanged-server static_headers authentication; otherwise they are replaced. Environment values merge by key, null values remove individual keys, and a null environment clears all variables. Hidden credentials are preserved unless explicitly changed or authentication is replaced; changing a remote server URL clears credentials for the old server. Call authorize explicitly after changing the server or authentication to reconnect.

| Direction | Type |
| --- | --- |
| Request | [`McpConnectionsUpdateBody`](./src/models/mcp_connections.rs) |
| Response | [`McpConnectionsUpdateResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        McpConnectionsUpdateBody::McpConnectionsUpdateBodyVariant1(McpConnectionsUpdateBodyVariant1::new(
            "remote".to_string(),
        )),
    )
    .send()
    .await?;
```

### Delete an MCP connection

Delete an MCP connection in the current organization.

| Direction | Type |
| --- | --- |
| Response | [`McpConnectionsDeleteResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Authorize an MCP connection

Connect or authorize a remote Streamable HTTP MCP connection, returning an OAuth URL when user authorization is required. Stdio connections are rejected because this action cannot authorize them.

| Direction | Type |
| --- | --- |
| Response | [`McpConnectionsAuthorizeResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .authorize("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Test an MCP connection

Test a remote MCP connection by connecting to its server. Stdio connections are rejected because the API does not execute arbitrary local commands.

| Direction | Type |
| --- | --- |
| Response | [`McpConnectionsTestResponse`](./src/models/mcp_connections.rs) |

```rust
let response = client
    .mcp_connections()
    .test("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `McpConnections Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse3`](./src/models/mcp_connections_shares.rs) |

```rust
let response = client.mcp_connections().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody3`](./src/models/mcp_connections_shares.rs) |
| Response | [`SharesCreateResponse3`](./src/models/mcp_connections_shares.rs) |

```rust
let response = client
    .mcp_connections()
    .shares()
    .create(
        "example",
        SharesCreateBody3::SharesCreateBody3Variant1(SharesCreateBody3Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse3`](./src/models/mcp_connections_shares.rs) |

```rust
let response = client
    .mcp_connections()
    .shares()
    .delete("example", "example")
    .send()
    .await?;
```

## `Memories`

### List memories

List your active persistent memories. Optionally search by query or filter by type.

| Direction | Type |
| --- | --- |
| Response | [`MemoriesListResponse`](./src/models/memories.rs) |

```rust
let response = client.memories().list().send().await?;
```

### Create a memory

Save a persistent memory for yourself across sessions. Memory names are unique per user.

| Direction | Type |
| --- | --- |
| Request | [`MemoriesCreateBody`](./src/models/memories.rs) |
| Response | [`MemoriesCreateResponse`](./src/models/memories.rs) |

```rust
let response = client
    .memories()
    .create(MemoriesCreateBody::new(
        "x".to_string(),
        MemoriesCreateBodyType::User,
        "x".to_string(),
        "".to_string(),
    ))
    .send()
    .await?;
```

### Retrieve a memory

Retrieve the full content and revision of one of your persistent memories.

| Direction | Type |
| --- | --- |
| Response | [`MemoriesRetrieveResponse`](./src/models/memories.rs) |

```rust
let response = client.memories().retrieve("example").send().await?;
```

### Update a memory

Update content, description or type. Pass the revision last retrieved to prevent overwriting concurrent changes.

| Direction | Type |
| --- | --- |
| Request | [`MemoriesUpdateBody`](./src/models/memories.rs) |
| Response | [`MemoriesUpdateResponse`](./src/models/memories.rs) |

```rust
let response = client
    .memories()
    .update("example", MemoriesUpdateBody::new(1))
    .send()
    .await?;
```

### Delete a memory

Archive one of your persistent memories, provided its revision has not changed.

| Direction | Type |
| --- | --- |
| Response | [`MemoriesDeleteResponse`](./src/models/memories.rs) |

```rust
let response = client.memories().delete("example", 1).send().await?;
```

## `Artifacts`

### List artifacts

List organization artifacts with optional session and type filters.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsListResponse`](./src/models/artifacts.rs) |

```rust
let response = client.artifacts().list().send().await?;
```

### Create an artifact

Create a file artifact for a session from inline content or an uploaded asset.

| Direction | Type |
| --- | --- |
| Request | [`ArtifactsCreateBody`](./src/models/artifacts.rs) |
| Response | [`ArtifactsCreateResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .create(ArtifactsCreateBody::new(
        "x".to_string(),
        ArtifactsCreateBodyOutput::ArtifactsCreateBodyOutputVariant1(ArtifactsCreateBodyOutputVariant1::new(
            "html".to_string(),
            "x".to_string(),
        )),
        "7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string(),
    ))
    .send()
    .await?;
```

### Retrieve an artifact

Retrieve an organization artifact by ID.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsRetrieveResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Retrieve a signed asset URL

Get a fresh signed download URL for an uploaded session asset by its asset ID.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsRetrieveAssetUrlResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .retrieve_asset_url("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Delete an artifact

Delete an organization artifact and its backing asset when present.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsDeleteResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### List file outputs shared with a team

List readable static file outputs independently shared with this team, without session or storage metadata.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsListOutputsResponse`](./src/models/artifacts.rs) |

```rust
let response = client.artifacts().list_outputs("example").send().await?;
```

### Read a shared file output

Read static file metadata through session access or a direct grant, without conversation or signed asset URLs.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsRetrieveOutputResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .retrieve_output("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Download a shared file output

Authorize each request and stream only the exact artifact file. Existing issued bearer URLs retain their original lifetime.

| Direction | Type |
| --- | --- |
| Response | `()` |

```rust
client
    .artifacts()
    .download_output("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Prepare a browser attachment download

Issue a 30-second ticket for this artifact content route only. Delivery rechecks current membership, role and artifact access; storage URLs stay private.

| Direction | Type |
| --- | --- |
| Response | [`ArtifactsCreateDownloadResponse`](./src/models/artifacts.rs) |

```rust
let response = client
    .artifacts()
    .create_download("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Artifacts Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse4`](./src/models/artifacts_shares.rs) |

```rust
let response = client.artifacts().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody4`](./src/models/artifacts_shares.rs) |
| Response | [`SharesCreateResponse4`](./src/models/artifacts_shares.rs) |

```rust
let response = client
    .artifacts()
    .shares()
    .create(
        "example",
        SharesCreateBody4::SharesCreateBody4Variant1(SharesCreateBody4Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse4`](./src/models/artifacts_shares.rs) |

```rust
let response = client.artifacts().shares().delete("example", "example").send().await?;
```

### `Artifacts Comments`

#### List file output comments

List review comments on a file output readable through session access or a direct grant.

| Direction | Type |
| --- | --- |
| Response | [`CommentsListResponse`](./src/models/comments.rs) |

```rust
let response = client
    .artifacts()
    .comments()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Comment on a file output

Leave review feedback, optionally quoting selected text, on a readable file output.

| Direction | Type |
| --- | --- |
| Request | [`CommentsCreateBody`](./src/models/comments.rs) |
| Response | [`CommentsCreateResponse`](./src/models/comments.rs) |

```rust
let response = client
    .artifacts()
    .comments()
    .create(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        CommentsCreateBody::new("x".to_string()),
    )
    .send()
    .await?;
```

#### Resolve or reopen a file output comment

Mark a review comment on a readable file output resolved or open.

| Direction | Type |
| --- | --- |
| Request | [`CommentsUpdateBody`](./src/models/comments.rs) |
| Response | [`CommentsUpdateResponse`](./src/models/comments.rs) |

```rust
let response = client
    .artifacts()
    .comments()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        CommentsUpdateBody::new(false),
    )
    .send()
    .await?;
```

## `Messages`

### List messages

List organization messages with optional session and thread filters.

| Direction | Type |
| --- | --- |
| Response | [`MessagesListResponse`](./src/models/messages.rs) |

```rust
let response = client.messages().list().send().await?;
```

### Create a message

Send a task or follow-up message to an existing session, resume work, or steer an active agent turn using deliveryMode. The agent works in the background: call waitForSession to be notified when it finishes.

| Direction | Type |
| --- | --- |
| Request | [`MessagesCreateBody`](./src/models/messages.rs) |
| Response | [`MessagesCreateResponse`](./src/models/messages.rs) |

```rust
let response = client
    .messages()
    .create(MessagesCreateBody::new(
        "x".to_string(),
        "7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string(),
    ))
    .send()
    .await?;
```

### Retrieve a message

Retrieve an organization message by ID.

| Direction | Type |
| --- | --- |
| Response | [`MessagesRetrieveResponse`](./src/models/messages.rs) |

```rust
let response = client
    .messages()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update a message

Update message content before its queued processing has started.

| Direction | Type |
| --- | --- |
| Request | [`MessagesUpdateBody`](./src/models/messages.rs) |
| Response | [`MessagesUpdateResponse`](./src/models/messages.rs) |

```rust
let response = client
    .messages()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", MessagesUpdateBody::new())
    .send()
    .await?;
```

### Delete a message

Delete a message and cancel its queued jobs, runtime turns, and active sandbox sessions.

| Direction | Type |
| --- | --- |
| Response | [`MessagesDeleteResponse`](./src/models/messages.rs) |

```rust
let response = client
    .messages()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `Models`

### List models

List the models available to the current organization, including enablement and inference-provider access.

| Direction | Type |
| --- | --- |
| Response | [`ModelsListResponse`](./src/models/models_resource.rs) |

```rust
let response = client.models().list().send().await?;
```

### Update a model

Manage workspace model access and provider.

| Direction | Type |
| --- | --- |
| Request | [`ModelsUpdateBody`](./src/models/models_resource.rs) |
| Response | [`ModelsUpdateResponse`](./src/models/models_resource.rs) |

```rust
let response = client
    .models()
    .update("example", ModelsUpdateBody::new())
    .send()
    .await?;
```

### `Models Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse5`](./src/models/models_shares.rs) |

```rust
let response = client.models().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody5`](./src/models/models_shares.rs) |
| Response | [`SharesCreateResponse5`](./src/models/models_shares.rs) |

```rust
let response = client
    .models()
    .shares()
    .create(
        "example",
        SharesCreateBody5::SharesCreateBody5Variant1(SharesCreateBody5Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse5`](./src/models/models_shares.rs) |

```rust
let response = client.models().shares().delete("example", "example").send().await?;
```

## `Runtimes`

### List runtimes

List execution runtimes and their compatible model references for the current organization.

| Direction | Type |
| --- | --- |
| Response | [`RuntimesListResponse`](./src/models/runtimes.rs) |

```rust
let response = client.runtimes().list().send().await?;
```

## `Users`

### Retrieve the current user

Retrieve the authenticated user.

| Direction | Type |
| --- | --- |
| Response | [`UsersMeResponse`](./src/models/users.rs) |

```rust
let response = client.users().me().send().await?;
```

### Retrieve a user

Retrieve a user profile visible to the caller.

| Direction | Type |
| --- | --- |
| Response | [`UsersRetrieveResponse`](./src/models/users.rs) |

```rust
let response = client.users().retrieve("example").send().await?;
```

### `Users Settings`

#### Retrieve user settings

Retrieve user preferences without exposing stored credentials.

| Direction | Type |
| --- | --- |
| Response | [`SettingsRetrieveResponse2`](./src/models/users_settings.rs) |

```rust
let response = client.users().settings().retrieve("example").send().await?;
```

#### Update user settings

Configure personal agent/model and project defaults, system instructions, follow-up queue/steer behavior, VM restart, commit signing/attribution, notifications, themes, and review layout. Updates preserve unrelated settings.

| Direction | Type |
| --- | --- |
| Request | [`SettingsUpdateBody2`](./src/models/users_settings.rs) |
| Response | [`SettingsUpdateResponse2`](./src/models/users_settings.rs) |

```rust
let response = client.users().settings().update("example").send().await?;
```

### `Users ConnectedAccounts`

#### List user connected accounts

List the user identity-provider accounts without returning credentials.

| Direction | Type |
| --- | --- |
| Response | [`ConnectedAccountsListResponse`](./src/models/connected_accounts.rs) |

```rust
let response = client.users().connected_accounts().list("example").send().await?;
```

#### Retrieve a user connected account

Retrieve one identity-provider account without returning credentials.

| Direction | Type |
| --- | --- |
| Response | [`ConnectedAccountsRetrieveResponse`](./src/models/connected_accounts.rs) |

```rust
let response = client
    .users()
    .connected_accounts()
    .retrieve("example", "example")
    .send()
    .await?;
```

### `Users Subscriptions`

#### Retrieve user subscriptions

Retrieve connection statuses and available ChatGPT and Claude usage. Provider usage errors are reported without failing the response.

| Direction | Type |
| --- | --- |
| Response | [`SubscriptionsRetrieveResponse2`](./src/models/users_subscriptions.rs) |

```rust
let response = client.users().subscriptions().retrieve("example").send().await?;
```

### `Users EnvironmentVariables`

#### List personal environment variables

List your personal environment variables in the current organization. Values are never returned.

| Direction | Type |
| --- | --- |
| Response | [`EnvironmentVariablesListResponse`](./src/models/users_environment_variables.rs) |

```rust
let response = client.users().environment_variables().list("example").send().await?;
```

#### Create a personal environment variable

Store an encrypted environment variable that is injected into every session you start in the current organization.

| Direction | Type |
| --- | --- |
| Request | [`EnvironmentVariablesCreateBody`](./src/models/users_environment_variables.rs) |
| Response | [`EnvironmentVariablesCreateResponse`](./src/models/users_environment_variables.rs) |

```rust
let response = client
    .users()
    .environment_variables()
    .create(
        "example",
        EnvironmentVariablesCreateBody::new("x".to_string(), "x".to_string()),
    )
    .send()
    .await?;
```

#### Delete a personal environment variable

Permanently delete a personal environment variable. Sessions started afterwards no longer receive it.

| Direction | Type |
| --- | --- |
| Response | [`EnvironmentVariablesDeleteResponse`](./src/models/users_environment_variables.rs) |

```rust
let response = client
    .users()
    .environment_variables()
    .delete("example", "7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Users ProfilePicture`

#### Retrieve a user profile picture

Redirect to a user's profile picture. Signed URLs are valid for one hour.

| Direction | Type |
| --- | --- |
| Response | `()` |

```rust
client.users().profile_picture().retrieve("example").send().await?;
```

#### Update your profile picture

Upload a JPEG, PNG, GIF, or WebP profile picture up to 5 MB.

| Direction | Type |
| --- | --- |
| Request | `tembo_rs::transport::multipart::Upload` |
| Response | [`ProfilePictureUpdateResponse`](./src/models/profile_picture.rs) |

```rust
let response = client
    .users()
    .profile_picture()
    .update(
        "example",
        tembo_rs::transport::multipart::Upload::from_bytes("example").filename("example.bin"),
    )
    .send()
    .await?;
```

#### Delete your profile picture

Delete your profile picture. This succeeds if no picture exists.

| Direction | Type |
| --- | --- |
| Response | [`ProfilePictureDeleteResponse`](./src/models/profile_picture.rs) |

```rust
let response = client.users().profile_picture().delete("example").send().await?;
```

## `Sessions`

### List sessions

List and search sessions, including active or archived sessions, with repository, project, creator, and source filters and cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`SessionsListResponse`](./src/models/sessions.rs) |

```rust
let response = client.sessions().list().send().await?;
```

### Create a session

Create a session for a task. Provide the initial prompt in description and optionally configure its repositories, agent, and Build (normal) or Plan (planning) mode. New sessions are private to their creator until shared through grants. The agent works in the background: call waitForSession to be notified when it finishes.

| Direction | Type |
| --- | --- |
| Request | [`SessionsCreateBody`](./src/models/sessions.rs) |
| Response | [`SessionsCreateResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .create(
        SessionsCreateBody::new("Fix the authentication bug in the login component".to_string())
            .with_agent("claudeCode:claude-fable-5-1".to_string())
            .with_base_branch("main".to_string())
            .with_mcp_servers(vec![])
            .with_project_id("your-project-id".to_string())
            .with_target_branch("main".to_string())
            .with_code_repository_ids(vec!["123e4567-e89b-12d3-a456-426614174000".to_string()])
            .with_visibility(SessionsCreateBodyVisibility::Private),
    )
    .send()
    .await?;
```

### Retrieve a session

Retrieve a session you have permission to access.

| Direction | Type |
| --- | --- |
| Response | [`SessionsRetrieveResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update a session

Update a session: archive or restore it, set priority, rename it, change agent/model, switch between Build (normal) and Plan (planning) modes, or configure its workspace and branches. Share it through its sharing subresource; the deprecated visibility field remains for older clients. Archiving uses level=0; restoring archived sessions uses level=1 and does not restart work. Use pins to pin or unpin sessions. Submit memoryMb alone to request asynchronous memory growth for a running adaptive sandbox within project limits; sandbox metrics report progress.

| Direction | Type |
| --- | --- |
| Request | [`SessionsUpdateBody`](./src/models/sessions.rs) |
| Response | [`SessionsUpdateResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", SessionsUpdateBody::new())
    .send()
    .await?;
```

### Delete a session

Archive a session and stop its VM without permanently deleting it. Equivalent to updateSession with level=0; restore with updateSession and level=1.

| Direction | Type |
| --- | --- |
| Response | [`SessionsDeleteResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Fork a session

Create an independent session from a fresh workspace snapshot, or the latest saved snapshot when stopped, without replaying messages or adding context. The fork returns right away and its messages queue until its workspace finishes booting.

| Direction | Type |
| --- | --- |
| Request | [`SessionsForkBody`](./src/models/sessions.rs) |
| Response | [`SessionsForkResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .fork("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Import a chat as a session

Create a private session from a chat in another coding agent app, such as Conductor, with its messages and agent activity. No agent run starts until a follow-up is sent, which receives the imported history as context. Importing the same chat again returns the existing session.

| Direction | Type |
| --- | --- |
| Request | [`SessionsImportBody`](./src/models/sessions.rs) |
| Response | [`SessionsImportResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .import(SessionsImportBody::new(
        SessionsImportBodySource::Conductor,
        "x".to_string(),
        "x".to_string(),
        vec![SessionsImportBodyMessage::new(
            "x".to_string(),
            SessionsImportBodyMessageRole::User,
            "".to_string(),
            chrono::Utc::now().fixed_offset(),
        )],
    ))
    .send()
    .await?;
```

### Stop a session

Interrupt active session work without archiving it. Continue with the next queued message, or set cancelQueued=true to cancel pending messages too.

| Direction | Type |
| --- | --- |
| Response | [`SessionsStopResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .stop("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### List session events

List recorded session stream events with cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`SessionsListEventsResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .list_events("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Wait for a session

Be notified when a session's work is done, instead of polling it: the request stays open and returns as soon as the session finishes or needs input, with the agent's final reply. If it returns timedOut, the session is still working; call it again. Follow-ups already queued count as work to wait for. Bots don't need it: sessions they start report back to them.

| Direction | Type |
| --- | --- |
| Response | [`SessionsWaitResponse`](./src/models/sessions.rs) |

```rust
let response = client
    .sessions()
    .wait("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Sessions Sources`

#### List session sources

List session sources in the authenticated organization.

| Direction | Type |
| --- | --- |
| Response | [`SourcesListResponse`](./src/models/sources.rs) |

```rust
let response = client.sessions().sources().list().send().await?;
```

#### Retrieve a session source

Retrieve one session source.

| Direction | Type |
| --- | --- |
| Response | [`SourcesRetrieveResponse`](./src/models/sources.rs) |

```rust
let response = client
    .sessions()
    .sources()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Sessions Diffs`

#### List session diffs

List recorded session diff metadata with cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`DiffsListResponse`](./src/models/diffs.rs) |

```rust
let response = client
    .sessions()
    .diffs()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Retrieve a session diff

Retrieve one recorded session diff and its content.

| Direction | Type |
| --- | --- |
| Response | [`DiffsRetrieveResponse`](./src/models/diffs.rs) |

```rust
let response = client
    .sessions()
    .diffs()
    .retrieve(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Sessions Inputs`

#### List session inputs

List pending questions for the active session agent.

| Direction | Type |
| --- | --- |
| Response | [`InputsListResponse`](./src/models/inputs.rs) |

```rust
let response = client
    .sessions()
    .inputs()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Update a session input

Answer a pending session question.

| Direction | Type |
| --- | --- |
| Request | [`InputsUpdateBody`](./src/models/inputs.rs) |
| Response | [`InputsUpdateResponse`](./src/models/inputs.rs) |

```rust
let response = client
    .sessions()
    .inputs()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "example",
        InputsUpdateBody::new(std::collections::BTreeMap::new()),
    )
    .send()
    .await?;
```

### `Sessions Queue`

#### Update a session queue

Replace the order of messages waiting in a session queue.

| Direction | Type |
| --- | --- |
| Request | [`QueueUpdateBody`](./src/models/queue.rs) |
| Response | [`QueueUpdateResponse`](./src/models/queue.rs) |

```rust
let response = client
    .sessions()
    .queue()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        QueueUpdateBody::new(vec!["7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string()]),
    )
    .send()
    .await?;
```

### `Sessions Commands`

#### List session commands

List slash commands available to the session runtime.

| Direction | Type |
| --- | --- |
| Response | [`CommandsListResponse`](./src/models/commands.rs) |

```rust
let response = client
    .sessions()
    .commands()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Sessions Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse6`](./src/models/sessions_shares.rs) |

```rust
let response = client.sessions().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody6`](./src/models/sessions_shares.rs) |
| Response | [`SharesCreateResponse6`](./src/models/sessions_shares.rs) |

```rust
let response = client
    .sessions()
    .shares()
    .create(
        "example",
        SharesCreateBody6::SharesCreateBody6Variant1(SharesCreateBody6Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse6`](./src/models/sessions_shares.rs) |

```rust
let response = client.sessions().shares().delete("example", "example").send().await?;
```

## `Projects`

### Update project defaults

Choose the default project and sandbox size for the organization.

| Direction | Type |
| --- | --- |
| Request | [`ProjectsUpdateDefaultsBody`](./src/models/projects.rs) |
| Response | [`ProjectsUpdateDefaultsResponse`](./src/models/projects.rs) |

```rust
let response = client
    .projects()
    .update_defaults(ProjectsUpdateDefaultsBody::new(None))
    .send()
    .await?;
```

### Retrieve project defaults

Get the default sandbox size and the largest size the plan allows.

| Direction | Type |
| --- | --- |
| Response | [`ProjectsRetrieveDefaultsResponse`](./src/models/projects.rs) |

```rust
let response = client.projects().retrieve_defaults().send().await?;
```

### List projects

List projects in the authenticated organization.

| Direction | Type |
| --- | --- |
| Response | [`ProjectsListResponse`](./src/models/projects.rs) |

```rust
let response = client.projects().list().send().await?;
```

### Create a project

Create a reusable project environment.

| Direction | Type |
| --- | --- |
| Request | [`ProjectsCreateBody`](./src/models/projects.rs) |
| Response | [`ProjectsCreateResponse`](./src/models/projects.rs) |

```rust
let response = client
    .projects()
    .create(ProjectsCreateBody::new("x".to_string()))
    .send()
    .await?;
```

### Retrieve a project

Retrieve project configuration. Use the project subresources to list snapshots, builds, schedules, and environment variables.

| Direction | Type |
| --- | --- |
| Response | [`ProjectsRetrieveResponse`](./src/models/projects.rs) |

```rust
let response = client.projects().retrieve("example").send().await?;
```

### Update a project

Update project repositories, setup script, agent instructions, environment variables, VM sizes and defaults; enable or pause scheduled builds or the warm pool; rename or customize its appearance.

| Direction | Type |
| --- | --- |
| Request | [`ProjectsUpdateBody`](./src/models/projects.rs) |
| Response | [`ProjectsUpdateResponse`](./src/models/projects.rs) |

```rust
let response = client
    .projects()
    .update("example", ProjectsUpdateBody::new())
    .send()
    .await?;
```

### Delete a project

Archive a project, remove its default VM-size assignments, and disable its build schedule. This does not permanently delete the project record.

| Direction | Type |
| --- | --- |
| Response | [`ProjectsDeleteResponse`](./src/models/projects.rs) |

```rust
let response = client.projects().delete("example").send().await?;
```

### Duplicate a project

Create a new project with the same configuration, environment variables, and schedule as an existing project. Snapshots are not copied.

| Direction | Type |
| --- | --- |
| Response | [`ProjectsDuplicateResponse`](./src/models/projects.rs) |

```rust
let response = client.projects().duplicate("example").send().await?;
```

### `Projects EnvironmentVariables`

#### List project environment variables

List environment-variable names without exposing values.

| Direction | Type |
| --- | --- |
| Response | [`EnvironmentVariablesListResponse2`](./src/models/projects_environment_variables.rs) |

```rust
let response = client.projects().environment_variables().list("example").send().await?;
```

#### Create project environment variables

Create one or more encrypted project environment variables.

| Direction | Type |
| --- | --- |
| Request | [`EnvironmentVariablesCreateBody2`](./src/models/projects_environment_variables.rs) |
| Response | [`EnvironmentVariablesCreateResponse2`](./src/models/projects_environment_variables.rs) |

```rust
let response = client
    .projects()
    .environment_variables()
    .create(
        "example",
        EnvironmentVariablesCreateBody2::new(vec![EnvironmentVariablesCreateBody2Secret::new(
            "".to_string(),
            "x".to_string(),
        )]),
    )
    .send()
    .await?;
```

#### Delete a project environment variable

Delete one encrypted project environment variable.

| Direction | Type |
| --- | --- |
| Response | [`EnvironmentVariablesDeleteResponse2`](./src/models/projects_environment_variables.rs) |

```rust
let response = client
    .projects()
    .environment_variables()
    .delete("example", "example")
    .send()
    .await?;
```

### `Projects Snapshots`

#### List project snapshots

List recent VM snapshots built for a project.

| Direction | Type |
| --- | --- |
| Response | [`SnapshotsListResponse`](./src/models/snapshots.rs) |

```rust
let response = client.projects().snapshots().list("example").send().await?;
```

#### Retrieve a project snapshot

Retrieve one project snapshot.

| Direction | Type |
| --- | --- |
| Response | [`SnapshotsRetrieveResponse`](./src/models/snapshots.rs) |

```rust
let response = client
    .projects()
    .snapshots()
    .retrieve("example", "example")
    .send()
    .await?;
```

#### Update a project snapshot

Rename a snapshot or choose whether it is pinned.

| Direction | Type |
| --- | --- |
| Request | [`SnapshotsUpdateBody`](./src/models/snapshots.rs) |
| Response | [`SnapshotsUpdateResponse`](./src/models/snapshots.rs) |

```rust
let response = client
    .projects()
    .snapshots()
    .update("example", "example", SnapshotsUpdateBody::new())
    .send()
    .await?;
```

#### Delete a project snapshot

Delete a project snapshot.

| Direction | Type |
| --- | --- |
| Response | [`SnapshotsDeleteResponse`](./src/models/snapshots.rs) |

```rust
let response = client
    .projects()
    .snapshots()
    .delete("example", "example")
    .send()
    .await?;
```

### `Projects Builds`

#### List project builds

List recent queued, running, and failed project builds.

| Direction | Type |
| --- | --- |
| Response | [`BuildsListResponse`](./src/models/builds.rs) |

```rust
let response = client.projects().builds().list("example").send().await?;
```

#### Create a project build

Build selected project sizes or rebuild one snapshot.

| Direction | Type |
| --- | --- |
| Request | [`BuildsCreateBody`](./src/models/builds.rs) |
| Response | [`BuildsCreateResponse`](./src/models/builds.rs) |

```rust
let response = client.projects().builds().create("example").send().await?;
```

#### Retrieve a project build

Retrieve project build status.

| Direction | Type |
| --- | --- |
| Response | [`BuildsRetrieveResponse`](./src/models/builds.rs) |

```rust
let response = client.projects().builds().retrieve("example", "example").send().await?;
```

#### Cancel a project build

Cancel an active queued or running project build.

| Direction | Type |
| --- | --- |
| Response | [`BuildsCancelResponse`](./src/models/builds.rs) |

```rust
let response = client.projects().builds().cancel("example", "example").send().await?;
```

### `Projects Schedules`

#### List project schedules

List schedules linked to a project.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesListResponse`](./src/models/projects_schedules.rs) |

```rust
let response = client.projects().schedules().list("example").send().await?;
```

#### Create a project schedule

Create a recurring project build schedule.

| Direction | Type |
| --- | --- |
| Request | [`SchedulesCreateBody`](./src/models/projects_schedules.rs) |
| Response | [`SchedulesCreateResponse`](./src/models/projects_schedules.rs) |

```rust
let response = client
    .projects()
    .schedules()
    .create("example", SchedulesCreateBody::new("x".to_string()))
    .send()
    .await?;
```

#### Retrieve a project schedule

Retrieve one project build schedule.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesRetrieveResponse`](./src/models/projects_schedules.rs) |

```rust
let response = client
    .projects()
    .schedules()
    .retrieve("example", "example")
    .send()
    .await?;
```

#### Update a project schedule

Update timing or enabled state for a project schedule.

| Direction | Type |
| --- | --- |
| Request | [`SchedulesUpdateBody`](./src/models/projects_schedules.rs) |
| Response | [`SchedulesUpdateResponse`](./src/models/projects_schedules.rs) |

```rust
let response = client
    .projects()
    .schedules()
    .update("example", "example", SchedulesUpdateBody::new())
    .send()
    .await?;
```

#### Delete a project schedule

Disable a project build schedule.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesDeleteResponse`](./src/models/projects_schedules.rs) |

```rust
let response = client
    .projects()
    .schedules()
    .delete("example", "example")
    .send()
    .await?;
```

### `Projects Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse7`](./src/models/projects_shares.rs) |

```rust
let response = client.projects().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody7`](./src/models/projects_shares.rs) |
| Response | [`SharesCreateResponse7`](./src/models/projects_shares.rs) |

```rust
let response = client
    .projects()
    .shares()
    .create(
        "example",
        SharesCreateBody7::SharesCreateBody7Variant1(SharesCreateBody7Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse7`](./src/models/projects_shares.rs) |

```rust
let response = client.projects().shares().delete("example", "example").send().await?;
```

## `Pins`

### List pins

List your pinned resources in pin order.

| Direction | Type |
| --- | --- |
| Response | [`PinsListResponse`](./src/models/pins.rs) |

```rust
let response = client.pins().list().send().await?;
```

### Create a pin

Pin a session, pull request, or project you have permission to access, or one of your folders.

| Direction | Type |
| --- | --- |
| Request | [`PinsCreateBody`](./src/models/pins.rs) |
| Response | [`PinsCreateResponse`](./src/models/pins.rs) |

```rust
let response = client
    .pins()
    .create(PinsCreateBody::new(
        PinsCreateBodyType::Session,
        "7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string(),
    ))
    .send()
    .await?;
```

### Update a pin

Reorder a pinned session, pull request, project, or folder before or after another pin for the authenticated user. Use createPin to pin a resource and deletePin to unpin it.

| Direction | Type |
| --- | --- |
| Request | [`PinsUpdateBody`](./src/models/pins.rs) |
| Response | [`PinsUpdateResponse`](./src/models/pins.rs) |

```rust
let response = client
    .pins()
    .update(
        "session".to_string(),
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        PinsUpdateBody::new(PinsUpdateBodyPlacement::new(
            PinsUpdateBodyPlacementTarget::new(
                PinsUpdateBodyPlacementTargetType::Session,
                "7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string(),
            ),
            PinsUpdateBodyPlacementPosition::Before,
        )),
    )
    .send()
    .await?;
```

### Delete a pin

Unpin a session, pull request, project, or folder for the authenticated user without deleting or archiving the resource.

| Direction | Type |
| --- | --- |
| Response | [`PinsDeleteResponse`](./src/models/pins.rs) |

```rust
let response = client
    .pins()
    .delete("session".to_string(), "7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `PullRequests`

### List pull requests

List pull requests for the authenticated organization with cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`PullRequestsListResponse`](./src/models/pull_requests.rs) |

```rust
let response = client.pull_requests().list().send().await?;
```

### Retrieve a pull request

Retrieve a pull request for the authenticated organization.

| Direction | Type |
| --- | --- |
| Response | [`PullRequestsRetrieveResponse`](./src/models/pull_requests.rs) |

```rust
let response = client
    .pull_requests()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `Automations`

### List automations

List automations available in your organization, with optional search, status, integration, and author filters.

| Direction | Type |
| --- | --- |
| Response | [`AutomationsListResponse`](./src/models/automations.rs) |

```rust
let response = client.automations().list().send().await?;
```

### Create an automation

Create an automation from instructions, a template, or another automation. sourceAgentId cannot be combined with other fields. Template creation accepts only templateName, name, and triggers; creation from scratch requires name.

| Direction | Type |
| --- | --- |
| Request | [`AutomationsCreateBody`](./src/models/automations.rs) |
| Response | [`AutomationsCreateResponse`](./src/models/automations.rs) |

```rust
let response = client.automations().create(AutomationsCreateBody::new()).send().await?;
```

### Retrieve an automation

Retrieve an automation and its configuration, repository associations, and run summary.

| Direction | Type |
| --- | --- |
| Response | [`AutomationsRetrieveResponse`](./src/models/automations.rs) |

```rust
let response = client
    .automations()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update an automation

Update automation instructions, model, workspace, repositories, or persistent state; enable or pause the automation; archive or restore it. enabled and archived also control its schedules and triggers. Supply expectedUpdatedAt to reject concurrent changes.

| Direction | Type |
| --- | --- |
| Request | [`AutomationsUpdateBody`](./src/models/automations.rs) |
| Response | [`AutomationsUpdateResponse`](./src/models/automations.rs) |

```rust
let response = client
    .automations()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", AutomationsUpdateBody::new())
    .send()
    .await?;
```

### Delete an automation

Archive an automation and disable its scheduled and triggered jobs without permanently deleting it. Restore with updateAutomation and archived=false.

| Direction | Type |
| --- | --- |
| Response | [`AutomationsDeleteResponse`](./src/models/automations.rs) |

```rust
let response = client
    .automations()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Automations Templates`

#### List automation templates

List reusable automation templates and their configuration requirements.

| Direction | Type |
| --- | --- |
| Response | [`TemplatesListResponse`](./src/models/automations_templates.rs) |

```rust
let response = client.automations().templates().list().send().await?;
```

#### Retrieve an automation template

Retrieve a reusable automation template by name, including its instructions and required parameters.

| Direction | Type |
| --- | --- |
| Response | [`TemplatesRetrieveResponse`](./src/models/automations_templates.rs) |

```rust
let response = client.automations().templates().retrieve("example").send().await?;
```

### `Automations Schedules`

#### List automation schedules

List the schedules configured for an automation.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesListResponse2`](./src/models/automations_schedules.rs) |

```rust
let response = client
    .automations()
    .schedules()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Create an automation schedule

Create a recurring schedule that starts automation runs using a cron expression.

| Direction | Type |
| --- | --- |
| Request | [`SchedulesCreateBody2`](./src/models/automations_schedules.rs) |
| Response | [`SchedulesCreateResponse2`](./src/models/automations_schedules.rs) |

```rust
let response = client
    .automations()
    .schedules()
    .create(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        SchedulesCreateBody2::new("x".to_string()),
    )
    .send()
    .await?;
```

#### Retrieve an automation schedule

Retrieve an automation schedule, including its enabled state and next execution time.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesRetrieveResponse2`](./src/models/automations_schedules.rs) |

```rust
let response = client
    .automations()
    .schedules()
    .retrieve(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

#### Update an automation schedule

Change an automation schedule cron expression. Use updateAutomation with enabled to enable or pause the automation and its schedules.

| Direction | Type |
| --- | --- |
| Request | [`SchedulesUpdateBody2`](./src/models/automations_schedules.rs) |
| Response | [`SchedulesUpdateResponse2`](./src/models/automations_schedules.rs) |

```rust
let response = client
    .automations()
    .schedules()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        SchedulesUpdateBody2::new("x".to_string()),
    )
    .send()
    .await?;
```

#### Delete an automation schedule

Delete a recurring automation schedule.

| Direction | Type |
| --- | --- |
| Response | [`SchedulesDeleteResponse2`](./src/models/automations_schedules.rs) |

```rust
let response = client
    .automations()
    .schedules()
    .delete(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Automations Triggers`

#### List automation triggers

List the integration events configured to start runs of an automation.

| Direction | Type |
| --- | --- |
| Response | [`TriggersListResponse`](./src/models/automations_triggers.rs) |

```rust
let response = client
    .automations()
    .triggers()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Create an automation trigger

Configure an integration event to start automation runs. Available filters depend on the integration and event name.

| Direction | Type |
| --- | --- |
| Request | [`TriggersCreateBody`](./src/models/automations_triggers.rs) |
| Response | [`TriggersCreateResponse`](./src/models/automations_triggers.rs) |

```rust
let response = client
    .automations()
    .triggers()
    .create(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        TriggersCreateBody::new("x".to_string()),
    )
    .send()
    .await?;
```

#### Retrieve an automation trigger

Retrieve an automation trigger and its integration event filters.

| Direction | Type |
| --- | --- |
| Response | [`TriggersRetrieveResponse`](./src/models/automations_triggers.rs) |

```rust
let response = client
    .automations()
    .triggers()
    .retrieve(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

#### Update an automation trigger

Change an automation trigger event, integration, or filters. Use updateAutomation with enabled to enable or pause the automation and its triggers.

| Direction | Type |
| --- | --- |
| Request | [`TriggersUpdateBody`](./src/models/automations_triggers.rs) |
| Response | [`TriggersUpdateResponse`](./src/models/automations_triggers.rs) |

```rust
let response = client
    .automations()
    .triggers()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        TriggersUpdateBody::new("x".to_string()),
    )
    .send()
    .await?;
```

#### Delete an automation trigger

Delete an integration event trigger for an automation.

| Direction | Type |
| --- | --- |
| Response | [`TriggersDeleteResponse`](./src/models/automations_triggers.rs) |

```rust
let response = client
    .automations()
    .triggers()
    .delete(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Automations Runs`

#### List automation runs

List executions of an automation, including status, linked session, measured duration, and failure summary.

| Direction | Type |
| --- | --- |
| Response | [`RunsListResponse`](./src/models/runs.rs) |

```rust
let response = client
    .automations()
    .runs()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Create an automation run

Queue an automation run. The entire JSON object body is passed to the automation as event input; no eventPayload wrapper is needed. Omit the body to run without event input. The response confirms queuing, not completed execution, and includes the run ID to poll for its status and session.

| Direction | Type |
| --- | --- |
| Request | `std::collections::BTreeMap<String, serde_json::Value>` |
| Response | [`RunsCreateResponse`](./src/models/runs.rs) |

```rust
let response = client
    .automations()
    .runs()
    .create("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Retrieve an automation run

Retrieve the status, linked session, measured duration, and failure summary of an automation run.

| Direction | Type |
| --- | --- |
| Response | [`RunsRetrieveResponse`](./src/models/runs.rs) |

```rust
let response = client
    .automations()
    .runs()
    .retrieve(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Automations ContentRevisions`

#### List automation instruction revisions

List saved revisions of an automation’s instruction JSON document, newest first. Revisions do not include other automation configuration. Author details are redacted from public API responses.

| Direction | Type |
| --- | --- |
| Response | [`ContentRevisionsListResponse`](./src/models/content_revisions.rs) |

```rust
let response = client
    .automations()
    .content_revisions()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Retrieve an automation instruction revision

Retrieve the instruction JSON document saved in one revision. Other automation configuration is not included. Author details are redacted from public API responses.

| Direction | Type |
| --- | --- |
| Response | [`ContentRevisionsRetrieveResponse`](./src/models/content_revisions.rs) |

```rust
let response = client
    .automations()
    .content_revisions()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7", 1)
    .send()
    .await?;
```

#### Restore automation instructions

Restore a saved instruction JSON document and its mentioned integrations, without reverting other automation configuration. A changed document creates a new revision attributed to the caller. Supply the automation’s current contentVersion as expectedContentVersion; a concurrent instruction change returns 409.

| Direction | Type |
| --- | --- |
| Request | [`ContentRevisionsRestoreBody`](./src/models/content_revisions.rs) |
| Response | [`ContentRevisionsRestoreResponse`](./src/models/content_revisions.rs) |

```rust
let response = client
    .automations()
    .content_revisions()
    .restore(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        1,
        ContentRevisionsRestoreBody::new(1),
    )
    .send()
    .await?;
```

### `Automations Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse8`](./src/models/automations_shares.rs) |

```rust
let response = client.automations().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody8`](./src/models/automations_shares.rs) |
| Response | [`SharesCreateResponse8`](./src/models/automations_shares.rs) |

```rust
let response = client
    .automations()
    .shares()
    .create(
        "example",
        SharesCreateBody8::SharesCreateBody8Variant1(SharesCreateBody8Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse8`](./src/models/automations_shares.rs) |

```rust
let response = client
    .automations()
    .shares()
    .delete("example", "example")
    .send()
    .await?;
```

## `Repositories`

### List repositories

List repositories in the authenticated organization. Defaults to enabled repositories.

| Direction | Type |
| --- | --- |
| Response | [`RepositoriesListResponse`](./src/models/repositories.rs) |

```rust
let response = client.repositories().list().send().await?;
```

### Retrieve a repository

Retrieve a repository in the authenticated organization.

| Direction | Type |
| --- | --- |
| Response | [`RepositoriesRetrieveResponse`](./src/models/repositories.rs) |

```rust
let response = client
    .repositories()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update a repository

Update repository configuration or enable or disable it.

| Direction | Type |
| --- | --- |
| Request | [`RepositoriesUpdateBody`](./src/models/repositories.rs) |
| Response | [`RepositoriesUpdateResponse`](./src/models/repositories.rs) |

```rust
let response = client
    .repositories()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", RepositoriesUpdateBody::new())
    .send()
    .await?;
```

## `Integrations`

### List integrations

List integrations visible to the current organization or authenticated admin.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsListResponse`](./src/models/integrations.rs) |

```rust
let response = client.integrations().list().send().await?;
```

### Create an integration

Connect AWS, BigQuery, GitLab, PostgreSQL, Snyk, OpenConnect VPN, or Tailscale using provider credentials. For browser-authorized providers, use listIntegrationProviders and authorizeIntegration instead.

| Direction | Type |
| --- | --- |
| Request | [`IntegrationsCreateBody`](./src/models/integrations.rs) |
| Response | [`IntegrationsCreateResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .create(IntegrationsCreateBody::IntegrationsCreateBodyVariant1(
        IntegrationsCreateBodyVariant1::new("x".to_string(), "x".to_string(), "aws".to_string()),
    ))
    .send()
    .await?;
```

### Retrieve an integration

Retrieve an integration and its configuration.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsRetrieveResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update an integration

Update integration settings such as the default repository, Slack channel restrictions, automatic solving, or Sentry environments; replace AWS or PostgreSQL configuration; rotate GitLab service account access tokens; set or remove Atlassian service-account credentials.

| Direction | Type |
| --- | --- |
| Request | [`IntegrationsUpdateBody`](./src/models/integrations.rs) |
| Response | [`IntegrationsUpdateResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        IntegrationsUpdateBody::IntegrationsUpdateBodyVariant1(IntegrationsUpdateBodyVariant1::new(
            IntegrationsUpdateBodyVariant1Settings::new(),
        )),
    )
    .send()
    .await?;
```

### Delete an integration

Uninstall an integration from its provider when supported, then delete it from Tembo.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsDeleteResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Authorize an integration

Return the provider authorization URL for an integration.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsAuthorizeResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .authorize("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Test an integration

Test the saved provider connection.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsTestResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .test("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Sync an integration

Queue or immediately perform an integration sync.

| Direction | Type |
| --- | --- |
| Request | [`IntegrationsSyncBody`](./src/models/integrations.rs) |
| Response | [`IntegrationsSyncResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .sync("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Sync eligible integrations

Queue integration and pull-request sync jobs for integrations with enabled repositories.

| Direction | Type |
| --- | --- |
| Request | [`IntegrationsSyncAllBody`](./src/models/integrations.rs) |
| Response | [`IntegrationsSyncAllResponse`](./src/models/integrations.rs) |

```rust
let response = client.integrations().sync_all().send().await?;
```

### Retrieve integration sync status

Count active sync jobs for an integration or eligible integrations.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsRetrieveSyncStatusResponse`](./src/models/integrations.rs) |

```rust
let response = client.integrations().retrieve_sync_status().send().await?;
```

### Retrieve an integration rate limit

Retrieve the GitHub installation rate-limit state.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsRetrieveRateLimitResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .retrieve_rate_limit("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### List Sentry environments

List environments visible to a Sentry integration.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsListSentryEnvironmentsResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .list_sentry_environments("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### List Slack channels

List channels visible to a Slack integration.

| Direction | Type |
| --- | --- |
| Response | [`IntegrationsListSlackChannelsResponse`](./src/models/integrations.rs) |

```rust
let response = client
    .integrations()
    .list_slack_channels("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Integrations Providers`

#### List integration providers

List providers available to the current organization.

| Direction | Type |
| --- | --- |
| Response | [`ProvidersListResponse`](./src/models/providers.rs) |

```rust
let response = client.integrations().providers().list().send().await?;
```

#### Discover Snyk organizations

Validate Snyk service-account credentials and list accessible organizations.

| Direction | Type |
| --- | --- |
| Request | [`ProvidersDiscoverSnykOrganizationsBody`](./src/models/providers.rs) |
| Response | [`ProvidersDiscoverSnykOrganizationsResponse`](./src/models/providers.rs) |

```rust
let response = client
    .integrations()
    .providers()
    .discover_snyk_organizations(ProvidersDiscoverSnykOrganizationsBody::new(
        "x".to_string(),
        "x".to_string(),
    ))
    .send()
    .await?;
```

### `Integrations Triggers`

#### List integration triggers

List visible automation triggers grouped by provider.

| Direction | Type |
| --- | --- |
| Response | [`TriggersListResponse2`](./src/models/integrations_triggers.rs) |

```rust
let response = client.integrations().triggers().list().send().await?;
```

#### Retrieve an integration trigger

Retrieve a trigger definition and its default filter values for an integration in the current organization.

| Direction | Type |
| --- | --- |
| Response | [`TriggersRetrieveResponse2`](./src/models/integrations_triggers.rs) |

```rust
let response = client
    .integrations()
    .triggers()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7", "example")
    .send()
    .await?;
```

#### List integration trigger filter options

List one cursor-page of selectable values for an integration trigger filter field, with optional search.

| Direction | Type |
| --- | --- |
| Response | [`TriggersListFilterOptionsResponse`](./src/models/integrations_triggers.rs) |

```rust
let response = client
    .integrations()
    .triggers()
    .list_filter_options("7c9e6679-7425-40de-944b-e07fc1f90ae7", "example", "example")
    .send()
    .await?;
```

### `Integrations Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse9`](./src/models/integrations_shares.rs) |

```rust
let response = client.integrations().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody9`](./src/models/integrations_shares.rs) |
| Response | [`SharesCreateResponse9`](./src/models/integrations_shares.rs) |

```rust
let response = client
    .integrations()
    .shares()
    .create(
        "example",
        SharesCreateBody9::SharesCreateBody9Variant1(SharesCreateBody9Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse9`](./src/models/integrations_shares.rs) |

```rust
let response = client
    .integrations()
    .shares()
    .delete("example", "example")
    .send()
    .await?;
```

## `Billing`

### Retrieve billing

Retrieve billing and credit information for the organization.

| Direction | Type |
| --- | --- |
| Response | [`BillingRetrieveResponse`](./src/models/billing.rs) |

```rust
let response = client.billing().retrieve().send().await?;
```

### List billing usage

List session usage by default, or include warm pool compute with the type filter. Uses cursor pagination.

| Direction | Type |
| --- | --- |
| Response | [`BillingListUsageResponse`](./src/models/billing.rs) |

```rust
let response = client.billing().list_usage().send().await?;
```

## `Budgets`

### List budgets

List budgets. Budgets count metered usage within each UTC calendar month, from the first day at 00:00 UTC inclusive to the next month start exclusive. Unused allowance does not roll over. Recorded usage blocks further work at usage checks; concurrent or in-flight work can exceed the budget.

| Direction | Type |
| --- | --- |
| Response | [`BudgetsListResponse`](./src/models/budgets.rs) |

```rust
let response = client.budgets().list().send().await?;
```

### Create a budget

Create a budget. Budgets count metered usage within each UTC calendar month, from the first day at 00:00 UTC inclusive to the next month start exclusive. Unused allowance does not roll over. Recorded usage blocks further work at usage checks; concurrent or in-flight work can exceed the budget.

| Direction | Type |
| --- | --- |
| Request | [`BudgetsCreateBody`](./src/models/budgets.rs) |
| Response | [`BudgetsCreateResponse`](./src/models/budgets.rs) |

```rust
let response = client
    .budgets()
    .create(BudgetsCreateBody::new(
        BudgetsCreateBodyTarget::BudgetsCreateBodyTargetVariant1(BudgetsCreateBodyTargetVariant1::new(
            "workspace".to_string(),
        )),
        0,
    ))
    .send()
    .await?;
```

### Read a budget with current usage

Read a budget with current usage. Budgets count metered usage within each UTC calendar month, from the first day at 00:00 UTC inclusive to the next month start exclusive. Unused allowance does not roll over. Recorded usage blocks further work at usage checks; concurrent or in-flight work can exceed the budget.

| Direction | Type |
| --- | --- |
| Response | [`BudgetsRetrieveResponse`](./src/models/budgets.rs) |

```rust
let response = client
    .budgets()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Update a budget

Update a budget. Budgets count metered usage within each UTC calendar month, from the first day at 00:00 UTC inclusive to the next month start exclusive. Unused allowance does not roll over. Recorded usage blocks further work at usage checks; concurrent or in-flight work can exceed the budget.

| Direction | Type |
| --- | --- |
| Request | [`BudgetsUpdateBody`](./src/models/budgets.rs) |
| Response | [`BudgetsUpdateResponse`](./src/models/budgets.rs) |

```rust
let response = client
    .budgets()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", BudgetsUpdateBody::new(0))
    .send()
    .await?;
```

### Delete a budget

Delete a budget. Budgets count metered usage within each UTC calendar month, from the first day at 00:00 UTC inclusive to the next month start exclusive. Unused allowance does not roll over. Recorded usage blocks further work at usage checks; concurrent or in-flight work can exceed the budget.

| Direction | Type |
| --- | --- |
| Response | [`BudgetsDeleteResponse`](./src/models/budgets.rs) |

```rust
let response = client
    .budgets()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `Folders`

### List folders

List the sidebar folders you use to organize sessions. Use listSessions with folderId to list the sessions in a folder.

| Direction | Type |
| --- | --- |
| Response | [`FoldersListResponse`](./src/models/folders.rs) |

```rust
let response = client.folders().list().send().await?;
```

### Create a folder

Create a sidebar folder for organizing sessions. New folders go first in your folder list; use createPin to pin one.

| Direction | Type |
| --- | --- |
| Request | [`FoldersCreateBody`](./src/models/folders.rs) |
| Response | [`FoldersCreateResponse`](./src/models/folders.rs) |

```rust
let response = client
    .folders()
    .create(FoldersCreateBody::new("x".to_string()))
    .send()
    .await?;
```

### Update a folder

Rename one of your sidebar folders, change its icon color, move it in your folder list, or add, reorder, or remove its sessions. Use updatePin to move a pinned folder among your pins.

| Direction | Type |
| --- | --- |
| Request | [`FoldersUpdateBody`](./src/models/folders.rs) |
| Response | [`FoldersUpdateResponse`](./src/models/folders.rs) |

```rust
let response = client
    .folders()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7", FoldersUpdateBody::new())
    .send()
    .await?;
```

### Delete a folder

Delete one of your sidebar folders. Its sessions are kept and return to your recent sessions.

| Direction | Type |
| --- | --- |
| Response | [`FoldersDeleteResponse`](./src/models/folders.rs) |

```rust
let response = client
    .folders()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

## `Live`

### Authorize a live connection

Issue a 30-second WebSocket ticket for one live connection that multiplexes resource subscriptions.

| Direction | Type |
| --- | --- |
| Response | [`LiveAuthorizeResponse`](./src/models/live.rs) |

```rust
let response = client.live().authorize().send().await?;
```

### Live resource subscriptions

Native WebSocket. Send `{ op: "subscribe", id, resource, input }`, `{ op: "unsubscribe", id }`, or `{ op: "ping" }`; receive `{ id, type: "ready" | "event" | "error" }` or `{ type: "pong" }`.

| Direction | Type |
| --- | --- |
| Response | [`WebSocketConnection<serde_json::Value, serde_json::Value>`](./src/websocket.rs) |

```rust
let _connection = client.live().connect("example").open().await?;
```

## `Bots`

### List Bots

List the Bots the caller owns or that are shared with them, newest first.

| Direction | Type |
| --- | --- |
| Response | [`BotsListResponse`](./src/models/bots.rs) |

```rust
let response = client.bots().list().send().await?;
```

### Create a Bot

Create a Bot: a long-lived agent with a name and standing instructions that can be messaged. The caller becomes its owner, and it is private to them unless `share` names others. It needs the `bot:write` permission. `projectId` is optional: with an active project in this workspace, the sessions the Bot starts use its environment and repositories; without one, they start without a project unless the Bot names one. `model` defaults to claude-opus-5-6 with the model's default effort and fast mode off. With `templateId`, the Bot starts from that template: its name, instructions, look and model settings fill in whatever the request leaves out, and a template model the workspace lacks falls back to the default.

| Direction | Type |
| --- | --- |
| Request | [`BotsCreateBody`](./src/models/bots.rs) |
| Response | [`BotsCreateResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .create()
    .body(tembo_rs::models::BotsCreateBody::new().with_name("My Bot"))
    .send()
    .await?;
```

### Retrieve a Bot

Retrieve a Bot the caller owns or that is shared with them, including its instructions and model settings.

| Direction | Type |
| --- | --- |
| Response | [`BotsRetrieveResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Change a Bot's instructions, name, avatar, model, effort or fast mode

Change a Bot's instructions, name, project, look (its drawn avatar), model, effort or fast mode. Only the Bot's owner can change it. Omitted fields keep their values; a null `projectId` removes the Bot's project. An uploaded profile image shows instead of the look until deleteBotIcon removes it.

| Direction | Type |
| --- | --- |
| Request | [`BotsUpdateBody`](./src/models/bots.rs) |
| Response | [`BotsUpdateResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .update("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Delete a Bot

| Direction | Type |
| --- | --- |
| Response | [`BotsDeleteResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Stop a Bot's current turn

| Direction | Type |
| --- | --- |
| Response | [`BotsStopResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .stop("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### Draft a Bot from a session

Draft a name, project and instructions for a new Bot that keeps doing a session's job, from a session the caller can read, such as the agent's own session when asked to turn itself into a Bot. This only drafts: it creates no Bot and changes nothing, the session included. To create the Bot, pass the returned `name`, `projectId` and `instructions` to createBot. It needs the `bot:write` permission, and Bots can't call it. Callers who can't read the session's messages get its title as the name and empty instructions. Each member's draft of a session is reused briefly, and past the per-member and per-workspace limits the session's title and task are returned as they are.

| Direction | Type |
| --- | --- |
| Request | [`BotsDraftFromSessionBody`](./src/models/bots.rs) |
| Response | [`BotsDraftFromSessionResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .draft_from_session(BotsDraftFromSessionBody::new(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7".to_string(),
    ))
    .send()
    .await?;
```

### Resume a Bot's stopped turn

Run a Bot's latest stopped turn again. Adds a message from the caller that quotes the stopped messages and asks the Bot to finish where it left off, then wakes it. Fails while the Bot is working, while messages wait to run, or when its latest turn wasn't stopped.

| Direction | Type |
| --- | --- |
| Response | [`BotsResumeResponse`](./src/models/bots.rs) |

```rust
let response = client
    .bots()
    .resume("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Bots Models`

#### List available Bot models

List the models a Bot can run on in this workspace, with the effort levels and fast mode each offers. Use a model name from here as `model` when creating or updating a Bot.

| Direction | Type |
| --- | --- |
| Response | [`ModelsListResponse2`](./src/models/bots_models.rs) |

```rust
let response = client.bots().models().list().send().await?;
```

### `Bots Messages`

#### List Bot messages

| Direction | Type |
| --- | --- |
| Response | [`MessagesListResponse2`](./src/models/bots_messages.rs) |

```rust
let response = client
    .bots()
    .messages()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Send a message to a Bot

| Direction | Type |
| --- | --- |
| Request | [`MessagesCreateBody2`](./src/models/bots_messages.rs) |
| Response | [`MessagesCreateResponse2`](./src/models/bots_messages.rs) |

```rust
let response = client
    .bots()
    .messages()
    .create(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        MessagesCreateBody2::new("x".to_string()),
    )
    .send()
    .await?;
```

### `Bots Exchanges`

#### Read the message history with another Bot

| Direction | Type |
| --- | --- |
| Response | [`ExchangesListResponse`](./src/models/exchanges.rs) |

```rust
let response = client
    .bots()
    .exchanges()
    .list(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Bots Routines`

#### List Bot routines

| Direction | Type |
| --- | --- |
| Response | [`RoutinesListResponse`](./src/models/routines.rs) |

```rust
let response = client
    .bots()
    .routines()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Create a routine for a Bot

| Direction | Type |
| --- | --- |
| Request | [`RoutinesCreateBody`](./src/models/routines.rs) |
| Response | [`RoutinesCreateResponse`](./src/models/routines.rs) |

```rust
let response = client
    .bots()
    .routines()
    .create(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        RoutinesCreateBody::new(
            "x".to_string(),
            "x".to_string(),
            RoutinesCreateBodySchedule::RoutinesCreateBodyScheduleVariant1(
                RoutinesCreateBodyScheduleVariant1::new("once".to_string(), chrono::Utc::now().fixed_offset()),
            ),
        ),
    )
    .send()
    .await?;
```

#### Pause or resume a Bot routine

| Direction | Type |
| --- | --- |
| Request | [`RoutinesUpdateBody`](./src/models/routines.rs) |
| Response | [`RoutinesUpdateResponse`](./src/models/routines.rs) |

```rust
let response = client
    .bots()
    .routines()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        RoutinesUpdateBody::new(false),
    )
    .send()
    .await?;
```

#### Delete a Bot routine

| Direction | Type |
| --- | --- |
| Response | [`RoutinesDeleteResponse`](./src/models/routines.rs) |

```rust
let response = client
    .bots()
    .routines()
    .delete(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Bots Icon`

#### Retrieve a short-lived URL for a Bot's profile image

| Direction | Type |
| --- | --- |
| Response | [`IconRetrieveResponse`](./src/models/icon.rs) |

```rust
let response = client
    .bots()
    .icon()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Upload or replace a Bot's profile image

| Direction | Type |
| --- | --- |
| Request | `tembo_rs::transport::multipart::Upload` |
| Response | [`IconUpdateResponse`](./src/models/icon.rs) |

```rust
let response = client
    .bots()
    .icon()
    .update(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        tembo_rs::transport::multipart::Upload::from_bytes("example").filename("example.bin"),
    )
    .send()
    .await?;
```

#### Remove a Bot's profile image

| Direction | Type |
| --- | --- |
| Response | [`IconDeleteResponse`](./src/models/icon.rs) |

```rust
let response = client
    .bots()
    .icon()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

### `Bots Shares`

#### List shares

List the people, teams and organization this is shared with. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesListResponse10`](./src/models/bots_shares.rs) |

```rust
let response = client.bots().shares().list("example").send().await?;
```

#### Share

Share with a person, a team or the whole organization. Each member then acts only as far as their role allows. Requires Write on it.

| Direction | Type |
| --- | --- |
| Request | [`SharesCreateBody10`](./src/models/bots_shares.rs) |
| Response | [`SharesCreateResponse10`](./src/models/bots_shares.rs) |

```rust
let response = client
    .bots()
    .shares()
    .create(
        "example",
        SharesCreateBody10::SharesCreateBody10Variant1(SharesCreateBody10Variant1::new(
            "user".to_string(),
            "x".to_string(),
        )),
    )
    .send()
    .await?;
```

#### Remove a share

Stop sharing with one person, team or the organization. Requires Write on it.

| Direction | Type |
| --- | --- |
| Response | [`SharesDeleteResponse10`](./src/models/bots_shares.rs) |

```rust
let response = client.bots().shares().delete("example", "example").send().await?;
```

### `Bots McpServers`

#### List a Bot's MCP servers and whether it can use each

| Direction | Type |
| --- | --- |
| Response | [`McpServersListResponse`](./src/models/mcp_servers.rs) |

```rust
let response = client
    .bots()
    .mcp_servers()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Remove one of the MCP servers a Bot can use

| Direction | Type |
| --- | --- |
| Response | [`McpServersRemoveResponse`](./src/models/mcp_servers.rs) |

```rust
let response = client
    .bots()
    .mcp_servers()
    .remove("7c9e6679-7425-40de-944b-e07fc1f90ae7", "example")
    .send()
    .await?;
```

#### `Bots McpServers Tools`

##### List the tools one of a Bot's MCP servers gives it

| Direction | Type |
| --- | --- |
| Response | [`ToolsListResponse`](./src/models/tools.rs) |

```rust
let response = client
    .bots()
    .mcp_servers()
    .tools()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7", "example")
    .send()
    .await?;
```

### `Bots McpRequests`

#### List a Bot's requests to enable or install MCP servers

| Direction | Type |
| --- | --- |
| Response | [`McpRequestsListResponse`](./src/models/mcp_requests.rs) |

```rust
let response = client
    .bots()
    .mcp_requests()
    .list("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Enable the workspace MCP server a Bot asked for

| Direction | Type |
| --- | --- |
| Response | [`McpRequestsEnableResponse`](./src/models/mcp_requests.rs) |

```rust
let response = client
    .bots()
    .mcp_requests()
    .enable(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

#### Remove the MCP server a Bot asked to stop using

| Direction | Type |
| --- | --- |
| Response | [`McpRequestsRemoveResponse`](./src/models/mcp_requests.rs) |

```rust
let response = client
    .bots()
    .mcp_requests()
    .remove(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

#### Install the MCP server a Bot asked for: returns where to sign in with OAuth, or connects it with an API key

| Direction | Type |
| --- | --- |
| Request | [`McpRequestsConnectBody`](./src/models/mcp_requests.rs) |
| Response | [`McpRequestsConnectResponse`](./src/models/mcp_requests.rs) |

```rust
let response = client
    .bots()
    .mcp_requests()
    .connect(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

#### Turn down the MCP server a Bot asked for

| Direction | Type |
| --- | --- |
| Response | [`McpRequestsDismissResponse`](./src/models/mcp_requests.rs) |

```rust
let response = client
    .bots()
    .mcp_requests()
    .dismiss(
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "7c9e6679-7425-40de-944b-e07fc1f90ae7",
    )
    .send()
    .await?;
```

### `Bots Slack`

#### Whether a Bot has its own Slack app, and whether it can get one

| Direction | Type |
| --- | --- |
| Response | [`SlackRetrieveResponse`](./src/models/slack.rs) |

```rust
let response = client
    .bots()
    .slack()
    .retrieve("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Create a Bot's own Slack app, or reuse it, and return where to install it

| Direction | Type |
| --- | --- |
| Request | [`SlackCreateBody`](./src/models/slack.rs) |
| Response | [`SlackCreateResponse`](./src/models/slack.rs) |

```rust
let response = client
    .bots()
    .slack()
    .create("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Delete a Bot's own Slack app

| Direction | Type |
| --- | --- |
| Response | [`SlackDeleteResponse`](./src/models/slack.rs) |

```rust
let response = client
    .bots()
    .slack()
    .delete("7c9e6679-7425-40de-944b-e07fc1f90ae7")
    .send()
    .await?;
```

#### Connect a Slack app configuration token, so the workspace's Bots can get their own Slack apps

| Direction | Type |
| --- | --- |
| Request | [`SlackConnectConfigurationBody`](./src/models/slack.rs) |
| Response | [`SlackConnectConfigurationResponse`](./src/models/slack.rs) |

```rust
let response = client
    .bots()
    .slack()
    .connect_configuration(SlackConnectConfigurationBody::new("x".to_string()))
    .send()
    .await?;
```

#### Finish installing a Bot's own Slack app, from the page Slack returns to, as the member who started it

| Direction | Type |
| --- | --- |
| Request | [`SlackCompleteInstallBody`](./src/models/slack.rs) |
| Response | [`SlackCompleteInstallResponse`](./src/models/slack.rs) |

```rust
let response = client
    .bots()
    .slack()
    .complete_install(SlackCompleteInstallBody::new("x".to_string(), "x".to_string()))
    .send()
    .await?;
```

### `Bots Templates`

#### List Bot templates

List the ready-made Bots a new Bot can start from, in the order they are listed. Pass a template id as `templateId` when creating a Bot.

| Direction | Type |
| --- | --- |
| Response | [`TemplatesListResponse2`](./src/models/bots_templates.rs) |

```rust
let response = client.bots().templates().list().send().await?;
```

#### Retrieve a Bot template

Retrieve a Bot template: its instructions, look and what it does.

| Direction | Type |
| --- | --- |
| Response | [`TemplatesRetrieveResponse2`](./src/models/bots_templates.rs) |

```rust
let response = client.bots().templates().retrieve("example").send().await?;
```
