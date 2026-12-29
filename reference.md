# TemboSdk Rust SDK Reference

## Operations

### client.api_keys().list()

List API keys

- HTTP: `GET /v1/api-keys`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.api_keys().create()

Create an API key

- HTTP: `POST /v1/api-keys`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.api_keys().retrieve(…)

Retrieve an API key

- HTTP: `GET /v1/api-keys/{apiKeyId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.api_keys().update(…)

Update an API key

- HTTP: `PATCH /v1/api-keys/{apiKeyId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.api_keys().delete(…)

Delete an API key

- HTTP: `DELETE /v1/api-keys/{apiKeyId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().list()

List skills

- HTTP: `GET /v1/skills`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().create(…)

Create a skill

- HTTP: `POST /v1/skills`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().retrieve(…)

Retrieve a skill

- HTTP: `GET /v1/skills/{skillId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().update(…)

Update a skill

- HTTP: `PATCH /v1/skills/{skillId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().delete(…)

Delete a skill

- HTTP: `DELETE /v1/skills/{skillId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.skills().marketplace().list()

List marketplace skills

- HTTP: `GET /v1/skills/marketplace`
- Response body: `application/json`
- Errors: `400, 404, 500, 502`

### client.skills().marketplace().retrieve(…)

Retrieve a marketplace skill

- HTTP: `GET /v1/skills/marketplace/{skillId}`
- Response body: `application/json`
- Errors: `400, 404, 500, 502`

### client.skills().shares().list(…)

List shares

- HTTP: `GET /v1/skills/{skillId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.skills().shares().create(…)

Share

- HTTP: `POST /v1/skills/{skillId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.skills().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/skills/{skillId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.insights().retrieve()

Retrieve insights

- HTTP: `GET /v1/insights`
- Response body: `application/json`
- Errors: `400, 409, 500`

### client.insights().update(…)

Update insights

- HTTP: `PATCH /v1/insights`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 409, 500`

### client.insights().list_members()

List insight members

- HTTP: `GET /v1/insights/members`
- Response body: `application/json`
- Errors: `400, 409, 500`

### client.insights().list_repositories()

List insight repositories

- HTTP: `GET /v1/insights/repositories`
- Response body: `application/json`
- Errors: `400, 409, 500`

### client.insights().list_teams()

List team usage insights

- HTTP: `GET /v1/insights/teams`
- Response body: `application/json`
- Errors: `400, 409, 500`

### client.audit_logs().list()

List organization audit logs

- HTTP: `GET /v1/audit-logs`
- Response body: `application/json`
- Errors: `403`

### client.audit_logs().list_filters()

List audit log filter options

- HTTP: `GET /v1/audit-logs/filters`
- Response body: `application/json`
- Errors: `403`

### client.organizations().create(…)

Create an organization

- HTTP: `POST /v1/organizations`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().retrieve(…)

Retrieve an organization

- HTTP: `GET /v1/organizations/{organizationId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().update(…)

Update an organization

- HTTP: `PATCH /v1/organizations/{organizationId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().delete(…)

Delete an organization

- HTTP: `DELETE /v1/organizations/{organizationId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().members().list(…)

List organization members

- HTTP: `GET /v1/organizations/{organizationId}/members`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().members().create(…)

Create an organization member

- HTTP: `POST /v1/organizations/{organizationId}/members`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().members().retrieve(…)

Retrieve an organization member

- HTTP: `GET /v1/organizations/{organizationId}/members/{memberId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().members().update(…)

Update an organization member

- HTTP: `PATCH /v1/organizations/{organizationId}/members/{memberId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().members().delete(…)

Remove an organization member

- HTTP: `DELETE /v1/organizations/{organizationId}/members/{memberId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().roles().list(…)

List organization roles

- HTTP: `GET /v1/organizations/{organizationId}/roles`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().roles().create(…)

Create a organization role

- HTTP: `POST /v1/organizations/{organizationId}/roles`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().roles().retrieve(…)

Retrieve an organization role

- HTTP: `GET /v1/organizations/{organizationId}/roles/{roleId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().roles().update(…)

Update a organization role

- HTTP: `PATCH /v1/organizations/{organizationId}/roles/{roleId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().roles().delete(…)

Archive a role with an explicit replacement

- HTTP: `DELETE /v1/organizations/{organizationId}/roles/{roleId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().list(…)

List teams

- HTTP: `GET /v1/organizations/{organizationId}/teams`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().create(…)

Create a team

- HTTP: `POST /v1/organizations/{organizationId}/teams`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().retrieve(…)

Retrieve a team

- HTTP: `GET /v1/organizations/{organizationId}/teams/{teamId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().update(…)

Rename a team or change its icon

- HTTP: `PATCH /v1/organizations/{organizationId}/teams/{teamId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().delete(…)

Delete a team, its memberships and its shares

- HTTP: `DELETE /v1/organizations/{organizationId}/teams/{teamId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().add_member(…)

Add a member to a team

- HTTP: `POST /v1/organizations/{organizationId}/teams/{teamId}/members`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().teams().remove_member(…)

Remove a member from a team

- HTTP: `DELETE /v1/organizations/{organizationId}/teams/{teamId}/members/{userId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().secrets().list(…)

List organization secrets

- HTTP: `GET /v1/organizations/{organizationId}/secrets`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().secrets().create(…)

Create an organization secret

- HTTP: `POST /v1/organizations/{organizationId}/secrets`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().secrets().retrieve(…)

Retrieve an organization secret

- HTTP: `GET /v1/organizations/{organizationId}/secrets/{secretId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().secrets().update(…)

Update an organization secret

- HTTP: `PATCH /v1/organizations/{organizationId}/secrets/{secretId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().secrets().delete(…)

Delete an organization secret

- HTTP: `DELETE /v1/organizations/{organizationId}/secrets/{secretId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().secrets().shares().list(…)

List shares

- HTTP: `GET /v1/organizations/{organizationId}/secrets/{secretId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().secrets().shares().create(…)

Share

- HTTP: `POST /v1/organizations/{organizationId}/secrets/{secretId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().secrets().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/organizations/{organizationId}/secrets/{secretId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.organizations().settings().retrieve(…)

Retrieve organization settings

- HTTP: `GET /v1/organizations/{organizationId}/settings`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().settings().update(…)

Update organization settings

- HTTP: `PATCH /v1/organizations/{organizationId}/settings`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().settings().validate_credentials(…)

Validate organization provider credentials

- HTTP: `POST /v1/organizations/{organizationId}/settings/validate-credentials`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 503`

### client.organizations().subscriptions().retrieve(…)

Retrieve organization subscriptions

- HTTP: `GET /v1/organizations/{organizationId}/subscriptions`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502, 503`

### client.mcp_connections().list()

List MCP connections

- HTTP: `GET /v1/mcp-connections`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().create(…)

Create an MCP connection

- HTTP: `POST /v1/mcp-connections`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().retrieve(…)

Retrieve an MCP connection

- HTTP: `GET /v1/mcp-connections/{mcpConnectionId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().update(…)

Update an MCP connection

- HTTP: `PATCH /v1/mcp-connections/{mcpConnectionId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().delete(…)

Delete an MCP connection

- HTTP: `DELETE /v1/mcp-connections/{mcpConnectionId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().authorize(…)

Authorize an MCP connection

- HTTP: `POST /v1/mcp-connections/{mcpConnectionId}/authorize`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().test(…)

Test an MCP connection

- HTTP: `POST /v1/mcp-connections/{mcpConnectionId}/test`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.mcp_connections().shares().list(…)

List shares

- HTTP: `GET /v1/mcp-connections/{mcpConnectionId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.mcp_connections().shares().create(…)

Share

- HTTP: `POST /v1/mcp-connections/{mcpConnectionId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.mcp_connections().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/mcp-connections/{mcpConnectionId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.memories().list()

List memories

- HTTP: `GET /v1/memories`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.memories().create(…)

Create a memory

- HTTP: `POST /v1/memories`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.memories().retrieve(…)

Retrieve a memory

- HTTP: `GET /v1/memories/{name}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.memories().update(…)

Update a memory

- HTTP: `PATCH /v1/memories/{name}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.memories().delete(…)

Delete a memory

- HTTP: `DELETE /v1/memories/{name}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.artifacts().list()

List artifacts

- HTTP: `GET /v1/artifacts`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().create(…)

Create an artifact

- HTTP: `POST /v1/artifacts`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().retrieve(…)

Retrieve an artifact

- HTTP: `GET /v1/artifacts/{artifactId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().retrieve_asset_url(…)

Retrieve a signed asset URL

- HTTP: `GET /v1/artifacts/assets/{assetId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().delete(…)

Delete an artifact

- HTTP: `DELETE /v1/artifacts/{artifactId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().list_outputs(…)

List file outputs shared with a team

- HTTP: `GET /v1/artifacts/outputs`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().retrieve_output(…)

Read a shared file output

- HTTP: `GET /v1/artifacts/{artifactId}/output`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().download_output(…)

Download a shared file output

- HTTP: `GET /v1/artifacts/{artifactId}/content`
- Errors: `404`

### client.artifacts().create_download(…)

Prepare a browser attachment download

- HTTP: `POST /v1/artifacts/{artifactId}/download`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().shares().list(…)

List shares

- HTTP: `GET /v1/artifacts/{artifactId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.artifacts().shares().create(…)

Share

- HTTP: `POST /v1/artifacts/{artifactId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.artifacts().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/artifacts/{artifactId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.artifacts().comments().list(…)

List file output comments

- HTTP: `GET /v1/artifacts/{artifactId}/comments`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().comments().create(…)

Comment on a file output

- HTTP: `POST /v1/artifacts/{artifactId}/comments`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.artifacts().comments().update(…)

Resolve or reopen a file output comment

- HTTP: `PATCH /v1/artifacts/{artifactId}/comments/{commentId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.messages().list()

List messages

- HTTP: `GET /v1/messages`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.messages().create(…)

Create a message

- HTTP: `POST /v1/messages`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 402, 403, 404, 409, 500`

### client.messages().retrieve(…)

Retrieve a message

- HTTP: `GET /v1/messages/{messageId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.messages().update(…)

Update a message

- HTTP: `PATCH /v1/messages/{messageId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.messages().delete(…)

Delete a message

- HTTP: `DELETE /v1/messages/{messageId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.models().list()

List models

- HTTP: `GET /v1/models`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.models().update(…)

Update a model

- HTTP: `PATCH /v1/models/{modelName}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.models().shares().list(…)

List shares

- HTTP: `GET /v1/models/{modelId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.models().shares().create(…)

Share

- HTTP: `POST /v1/models/{modelId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.models().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/models/{modelId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.runtimes().list()

List runtimes

- HTTP: `GET /v1/runtimes`
- Response body: `application/json`
- Errors: `400`

### client.users().me()

Retrieve the current user

- HTTP: `GET /v1/users/me`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().retrieve(…)

Retrieve a user

- HTTP: `GET /v1/users/{userId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().settings().retrieve(…)

Retrieve user settings

- HTTP: `GET /v1/users/{userId}/settings`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().settings().update(…)

Update user settings

- HTTP: `PATCH /v1/users/{userId}/settings`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().connected_accounts().list(…)

List user connected accounts

- HTTP: `GET /v1/users/{userId}/connected-accounts`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().connected_accounts().retrieve(…)

Retrieve a user connected account

- HTTP: `GET /v1/users/{userId}/connected-accounts/{connectedAccountId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().subscriptions().retrieve(…)

Retrieve user subscriptions

- HTTP: `GET /v1/users/{userId}/subscriptions`
- Response body: `application/json`
- Errors: `400, 403, 404, 500, 502`

### client.users().environment_variables().list(…)

List personal environment variables

- HTTP: `GET /v1/users/{userId}/environment-variables`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().environment_variables().create(…)

Create a personal environment variable

- HTTP: `POST /v1/users/{userId}/environment-variables`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.users().environment_variables().delete(…)

Delete a personal environment variable

- HTTP: `DELETE /v1/users/{userId}/environment-variables/{environmentVariableId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 500`

### client.users().profile_picture().retrieve(…)

Retrieve a user profile picture

- HTTP: `GET /v1/users/{userId}/profile-picture`
- Errors: `400, 401, 403, 404, 500, 503`

### client.users().profile_picture().update(…)

Update your profile picture

- HTTP: `PUT /v1/users/{userId}/profile-picture`
- Request body: `multipart/form-data`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 413, 500, 503`

### client.users().profile_picture().delete(…)

Delete your profile picture

- HTTP: `DELETE /v1/users/{userId}/profile-picture`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 500, 503`

### client.sessions().list()

List sessions

- HTTP: `GET /v1/sessions`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().create(…)

Create a session

- HTTP: `POST /v1/sessions`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().retrieve(…)

Retrieve a session

- HTTP: `GET /v1/sessions/{sessionId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().update(…)

Update a session

- HTTP: `PATCH /v1/sessions/{sessionId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().delete(…)

Delete a session

- HTTP: `DELETE /v1/sessions/{sessionId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().fork(…)

Fork a session

- HTTP: `POST /v1/sessions/{sessionId}/fork`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().import(…)

Import a chat as a session

- HTTP: `POST /v1/sessions/import`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().stop(…)

Stop a session

- HTTP: `POST /v1/sessions/{sessionId}/stop`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().list_events(…)

List session events

- HTTP: `GET /v1/sessions/{sessionId}/events`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().wait(…)

Wait for a session

- HTTP: `GET /v1/sessions/{sessionId}/wait`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().sources().list()

List session sources

- HTTP: `GET /v1/sessions/sources`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().sources().retrieve(…)

Retrieve a session source

- HTTP: `GET /v1/sessions/sources/{sourceId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().diffs().list(…)

List session diffs

- HTTP: `GET /v1/sessions/{sessionId}/diffs`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().diffs().retrieve(…)

Retrieve a session diff

- HTTP: `GET /v1/sessions/{sessionId}/diffs/{diffId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().inputs().list(…)

List session inputs

- HTTP: `GET /v1/sessions/{sessionId}/inputs`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().inputs().update(…)

Update a session input

- HTTP: `PATCH /v1/sessions/{sessionId}/inputs/{inputId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().queue().update(…)

Update a session queue

- HTTP: `PUT /v1/sessions/{sessionId}/queue`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().commands().list(…)

List session commands

- HTTP: `GET /v1/sessions/{sessionId}/commands`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502`

### client.sessions().shares().list(…)

List shares

- HTTP: `GET /v1/sessions/{sessionId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.sessions().shares().create(…)

Share

- HTTP: `POST /v1/sessions/{sessionId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.sessions().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/sessions/{sessionId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.projects().update_defaults(…)

Update project defaults

- HTTP: `PUT /v1/projects/defaults`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().retrieve_defaults()

Retrieve project defaults

- HTTP: `GET /v1/projects/defaults`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().list()

List projects

- HTTP: `GET /v1/projects`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().create(…)

Create a project

- HTTP: `POST /v1/projects`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().retrieve(…)

Retrieve a project

- HTTP: `GET /v1/projects/{projectId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().update(…)

Update a project

- HTTP: `PATCH /v1/projects/{projectId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().delete(…)

Delete a project

- HTTP: `DELETE /v1/projects/{projectId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().duplicate(…)

Duplicate a project

- HTTP: `POST /v1/projects/{projectId}/duplicate`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().environment_variables().list(…)

List project environment variables

- HTTP: `GET /v1/projects/{projectId}/environment-variables`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().environment_variables().create(…)

Create project environment variables

- HTTP: `POST /v1/projects/{projectId}/environment-variables`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().environment_variables().delete(…)

Delete a project environment variable

- HTTP: `DELETE /v1/projects/{projectId}/environment-variables/{key}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().snapshots().list(…)

List project snapshots

- HTTP: `GET /v1/projects/{projectId}/snapshots`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().snapshots().retrieve(…)

Retrieve a project snapshot

- HTTP: `GET /v1/projects/{projectId}/snapshots/{snapshotId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().snapshots().update(…)

Update a project snapshot

- HTTP: `PATCH /v1/projects/{projectId}/snapshots/{snapshotId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().snapshots().delete(…)

Delete a project snapshot

- HTTP: `DELETE /v1/projects/{projectId}/snapshots/{snapshotId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().builds().list(…)

List project builds

- HTTP: `GET /v1/projects/{projectId}/builds`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().builds().create(…)

Create a project build

- HTTP: `POST /v1/projects/{projectId}/builds`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().builds().retrieve(…)

Retrieve a project build

- HTTP: `GET /v1/projects/{projectId}/builds/{buildId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().builds().cancel(…)

Cancel a project build

- HTTP: `POST /v1/projects/{projectId}/builds/{buildId}/cancel`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().schedules().list(…)

List project schedules

- HTTP: `GET /v1/projects/{projectId}/schedules`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().schedules().create(…)

Create a project schedule

- HTTP: `POST /v1/projects/{projectId}/schedules`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().schedules().retrieve(…)

Retrieve a project schedule

- HTTP: `GET /v1/projects/{projectId}/schedules/{scheduleId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().schedules().update(…)

Update a project schedule

- HTTP: `PATCH /v1/projects/{projectId}/schedules/{scheduleId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().schedules().delete(…)

Delete a project schedule

- HTTP: `DELETE /v1/projects/{projectId}/schedules/{scheduleId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.projects().shares().list(…)

List shares

- HTTP: `GET /v1/projects/{projectId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.projects().shares().create(…)

Share

- HTTP: `POST /v1/projects/{projectId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.projects().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/projects/{projectId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.pins().list()

List pins

- HTTP: `GET /v1/pins`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.pins().create(…)

Create a pin

- HTTP: `POST /v1/pins`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.pins().update(…)

Update a pin

- HTTP: `PATCH /v1/pins/{resourceType}/{resourceId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.pins().delete(…)

Delete a pin

- HTTP: `DELETE /v1/pins/{resourceType}/{resourceId}`
- Response body: `application/json`
- Errors: `400, 404, 500`

### client.pull_requests().list()

List pull requests

- HTTP: `GET /v1/pull-requests`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.pull_requests().retrieve(…)

Retrieve a pull request

- HTTP: `GET /v1/pull-requests/{pullRequestId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500, 502`

### client.automations().list()

List automations

- HTTP: `GET /v1/automations`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().create(…)

Create an automation

- HTTP: `POST /v1/automations`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().retrieve(…)

Retrieve an automation

- HTTP: `GET /v1/automations/{agentId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().update(…)

Update an automation

- HTTP: `PATCH /v1/automations/{agentId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().delete(…)

Delete an automation

- HTTP: `DELETE /v1/automations/{agentId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().templates().list()

List automation templates

- HTTP: `GET /v1/automations/templates`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().templates().retrieve(…)

Retrieve an automation template

- HTTP: `GET /v1/automations/templates/{templateName}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().schedules().list(…)

List automation schedules

- HTTP: `GET /v1/automations/{agentId}/schedules`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().schedules().create(…)

Create an automation schedule

- HTTP: `POST /v1/automations/{agentId}/schedules`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().schedules().retrieve(…)

Retrieve an automation schedule

- HTTP: `GET /v1/automations/{agentId}/schedules/{scheduleId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().schedules().update(…)

Update an automation schedule

- HTTP: `PATCH /v1/automations/{agentId}/schedules/{scheduleId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().schedules().delete(…)

Delete an automation schedule

- HTTP: `DELETE /v1/automations/{agentId}/schedules/{scheduleId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().triggers().list(…)

List automation triggers

- HTTP: `GET /v1/automations/{agentId}/triggers`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().triggers().create(…)

Create an automation trigger

- HTTP: `POST /v1/automations/{agentId}/triggers`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().triggers().retrieve(…)

Retrieve an automation trigger

- HTTP: `GET /v1/automations/{agentId}/triggers/{triggerId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().triggers().update(…)

Update an automation trigger

- HTTP: `PATCH /v1/automations/{agentId}/triggers/{triggerId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().triggers().delete(…)

Delete an automation trigger

- HTTP: `DELETE /v1/automations/{agentId}/triggers/{triggerId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().runs().list(…)

List automation runs

- HTTP: `GET /v1/automations/{agentId}/runs`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().runs().create(…)

Create an automation run

- HTTP: `POST /v1/automations/{agentId}/runs`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 500`

### client.automations().runs().retrieve(…)

Retrieve an automation run

- HTTP: `GET /v1/automations/{agentId}/runs/{runId}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().content_revisions().list(…)

List automation instruction revisions

- HTTP: `GET /v1/automations/{agentId}/content-revisions`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().content_revisions().retrieve(…)

Retrieve an automation instruction revision

- HTTP: `GET /v1/automations/{agentId}/content-revisions/{version}`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().content_revisions().restore(…)

Restore automation instructions

- HTTP: `POST /v1/automations/{agentId}/content-revisions/{version}/restore`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409, 500`

### client.automations().shares().list(…)

List shares

- HTTP: `GET /v1/automations/{agentId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.automations().shares().create(…)

Share

- HTTP: `POST /v1/automations/{agentId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.automations().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/automations/{agentId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.repositories().list()

List repositories

- HTTP: `GET /v1/repositories`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 504`

### client.repositories().retrieve(…)

Retrieve a repository

- HTTP: `GET /v1/repositories/{repositoryId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 504`

### client.repositories().update(…)

Update a repository

- HTTP: `PATCH /v1/repositories/{repositoryId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 504`

### client.integrations().list()

List integrations

- HTTP: `GET /v1/integrations`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().create(…)

Create an integration

- HTTP: `POST /v1/integrations`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().retrieve(…)

Retrieve an integration

- HTTP: `GET /v1/integrations/{integrationId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().update(…)

Update an integration

- HTTP: `PATCH /v1/integrations/{integrationId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().delete(…)

Delete an integration

- HTTP: `DELETE /v1/integrations/{integrationId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().authorize(…)

Authorize an integration

- HTTP: `POST /v1/integrations/{integrationId}/authorize`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().test(…)

Test an integration

- HTTP: `POST /v1/integrations/{integrationId}/test`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().sync(…)

Sync an integration

- HTTP: `POST /v1/integrations/{integrationId}/sync`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().sync_all()

Sync eligible integrations

- HTTP: `POST /v1/integrations/sync`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().retrieve_sync_status()

Retrieve integration sync status

- HTTP: `GET /v1/integrations/sync/status`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().retrieve_rate_limit(…)

Retrieve an integration rate limit

- HTTP: `GET /v1/integrations/{integrationId}/rate-limit`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().list_sentry_environments(…)

List Sentry environments

- HTTP: `GET /v1/integrations/{integrationId}/sentry-environments`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().list_slack_channels(…)

List Slack channels

- HTTP: `GET /v1/integrations/{integrationId}/slack-channels`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().providers().list()

List integration providers

- HTTP: `GET /v1/integrations/providers`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().providers().discover_snyk_organizations(…)

Discover Snyk organizations

- HTTP: `POST /v1/integrations/providers/snyk/organizations`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().triggers().list()

List integration triggers

- HTTP: `GET /v1/integrations/triggers`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().triggers().retrieve(…)

Retrieve an integration trigger

- HTTP: `GET /v1/integrations/{integrationId}/triggers/{triggerName}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().triggers().list_filter_options(…)

List integration trigger filter options

- HTTP: `GET /v1/integrations/{integrationId}/triggers/{triggerName}/filter-options/{field}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 500, 502, 503, 504`

### client.integrations().shares().list(…)

List shares

- HTTP: `GET /v1/integrations/{integrationId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.integrations().shares().create(…)

Share

- HTTP: `POST /v1/integrations/{integrationId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.integrations().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/integrations/{integrationId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.billing().retrieve()

Retrieve billing

- HTTP: `GET /v1/billing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 502`

### client.billing().list_usage()

List billing usage

- HTTP: `GET /v1/billing/usage`
- Response body: `application/json`
- Errors: `400, 403, 404, 409, 502`

### client.budgets().list()

List budgets

- HTTP: `GET /v1/budgets`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.budgets().create(…)

Create a budget

- HTTP: `POST /v1/budgets`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.budgets().retrieve(…)

Read a budget with current usage

- HTTP: `GET /v1/budgets/{budgetId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.budgets().update(…)

Update a budget

- HTTP: `PATCH /v1/budgets/{budgetId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.budgets().delete(…)

Delete a budget

- HTTP: `DELETE /v1/budgets/{budgetId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.folders().list()

List folders

- HTTP: `GET /v1/folders`
- Response body: `application/json`
- Errors: `400, 404, 409`

### client.folders().create(…)

Create a folder

- HTTP: `POST /v1/folders`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409`

### client.folders().update(…)

Update a folder

- HTTP: `PATCH /v1/folders/{folderId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 404, 409`

### client.folders().delete(…)

Delete a folder

- HTTP: `DELETE /v1/folders/{folderId}`
- Response body: `application/json`
- Errors: `400, 404, 409`

### client.live().authorize()

Authorize a live connection

- HTTP: `POST /v1/live`
- Response body: `application/json`
- Errors: `401`

### client.live().connect(…)

Live resource subscriptions

- HTTP: `GET /v1/live`
- Errors: `401`

### client.bots().list()

List Bots

- HTTP: `GET /v1/bots`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().create()

Create a Bot

- HTTP: `POST /v1/bots`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().retrieve(…)

Retrieve a Bot

- HTTP: `GET /v1/bots/{botId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().update(…)

Change a Bot's instructions, name, avatar, model, effort or fast mode

- HTTP: `PATCH /v1/bots/{botId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().delete(…)

Delete a Bot

- HTTP: `DELETE /v1/bots/{botId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().stop(…)

Stop a Bot's current turn

- HTTP: `POST /v1/bots/{botId}/stop`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().draft_from_session(…)

Draft a Bot from a session

- HTTP: `POST /v1/bots/draft-from-session`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().resume(…)

Resume a Bot's stopped turn

- HTTP: `POST /v1/bots/{botId}/resume`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().models().list()

List available Bot models

- HTTP: `GET /v1/bots/models`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().messages().list(…)

List Bot messages

- HTTP: `GET /v1/bots/{botId}/messages`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().messages().create(…)

Send a message to a Bot

- HTTP: `POST /v1/bots/{botId}/messages`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().exchanges().list(…)

Read the message history with another Bot

- HTTP: `GET /v1/bots/{botId}/exchanges/{peerId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().routines().list(…)

List Bot routines

- HTTP: `GET /v1/bots/{botId}/routines`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().routines().create(…)

Create a routine for a Bot

- HTTP: `POST /v1/bots/{botId}/routines`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 503`

### client.bots().routines().update(…)

Pause or resume a Bot routine

- HTTP: `PATCH /v1/bots/{botId}/routines/{routineId}`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 503`

### client.bots().routines().delete(…)

Delete a Bot routine

- HTTP: `DELETE /v1/bots/{botId}/routines/{routineId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().icon().retrieve(…)

Retrieve a short-lived URL for a Bot's profile image

- HTTP: `GET /v1/bots/{botId}/icon`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 503`

### client.bots().icon().update(…)

Upload or replace a Bot's profile image

- HTTP: `PUT /v1/bots/{botId}/icon`
- Request body: `multipart/form-data`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 503`

### client.bots().icon().delete(…)

Remove a Bot's profile image

- HTTP: `DELETE /v1/bots/{botId}/icon`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().shares().list(…)

List shares

- HTTP: `GET /v1/bots/{botId}/sharing`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.bots().shares().create(…)

Share

- HTTP: `POST /v1/bots/{botId}/sharing`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.bots().shares().delete(…)

Remove a share

- HTTP: `DELETE /v1/bots/{botId}/sharing/{shareId}`
- Response body: `application/json`
- Errors: `400, 403, 404, 409`

### client.bots().mcp_servers().list(…)

List a Bot's MCP servers and whether it can use each

- HTTP: `GET /v1/bots/{botId}/mcp-servers`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().mcp_servers().remove(…)

Remove one of the MCP servers a Bot can use

- HTTP: `DELETE /v1/bots/{botId}/mcp-servers/{serverId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().mcp_servers().tools().list(…)

List the tools one of a Bot's MCP servers gives it

- HTTP: `GET /v1/bots/{botId}/mcp-servers/{serverId}/tools`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().mcp_requests().list(…)

List a Bot's requests to enable or install MCP servers

- HTTP: `GET /v1/bots/{botId}/mcp-requests`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().mcp_requests().enable(…)

Enable the workspace MCP server a Bot asked for

- HTTP: `POST /v1/bots/{botId}/mcp-requests/{requestId}/enable`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().mcp_requests().remove(…)

Remove the MCP server a Bot asked to stop using

- HTTP: `POST /v1/bots/{botId}/mcp-requests/{requestId}/remove`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().mcp_requests().connect(…)

Install the MCP server a Bot asked for: returns where to sign in with OAuth, or connects it with an API key

- HTTP: `POST /v1/bots/{botId}/mcp-requests/{requestId}/connect`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().mcp_requests().dismiss(…)

Turn down the MCP server a Bot asked for

- HTTP: `POST /v1/bots/{botId}/mcp-requests/{requestId}/dismiss`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409`

### client.bots().slack().retrieve(…)

Whether a Bot has its own Slack app, and whether it can get one

- HTTP: `GET /v1/bots/{botId}/slack`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().slack().create(…)

Create a Bot's own Slack app, or reuse it, and return where to install it

- HTTP: `POST /v1/bots/{botId}/slack`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 409, 502`

### client.bots().slack().delete(…)

Delete a Bot's own Slack app

- HTTP: `DELETE /v1/bots/{botId}/slack`
- Response body: `application/json`
- Errors: `400, 401, 403, 404, 502`

### client.bots().slack().connect_configuration(…)

Connect a Slack app configuration token, so the workspace's Bots can get their own Slack apps

- HTTP: `PUT /v1/bots/slack/app-configuration`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().slack().complete_install(…)

Finish installing a Bot's own Slack app, from the page Slack returns to, as the member who started it

- HTTP: `POST /v1/bots/slack/install`
- Request body: `application/json`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().templates().list()

List Bot templates

- HTTP: `GET /v1/bots/templates`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

### client.bots().templates().retrieve(…)

Retrieve a Bot template

- HTTP: `GET /v1/bots/templates/{templateId}`
- Response body: `application/json`
- Errors: `400, 401, 403, 404`

## Models

- `RuntimeAgentOptions`
- `AgentOptionsInput`
- `TipTapLinkMark`
- `TipTapExtensionAttributes`
- `TipTapMark`
- `TipTapImageAttributes`
- `TipTapMentionAttributes`
- `TipTapNode`
- `TipTapImageNode`
- `TipTapMentionNode`
- `TipTapHeadingNode`
- `TipTapOrderedListNode`
- `TipTapTaskItemNode`
- `TipTapCodeBlockNode`
- `TipTapContentNode`
- `CustomDocument`
- `TipTapDocument`
- `AgentOptions`
- `SessionDocumentNode`
- `SessionTipTapDocument`
- `SessionEventData`
- `AtlassianIssueAddedToBoardFilters`
- `AtlassianIssueAssignedToUserFilters`
- `AtlassianIssueCommentCreatedFilters`
- `AtlassianIssueCreatedFilters`
- `AtlassianIssueLabelAddedFilters`
- `AtlassianIssueStatusChangedFilters`
- `AtlassianIssueUpdatedFilters`
- `BitbucketPullRequestOpenedFilters`
- `GithubCreateFilters`
- `GithubDependabotAlertAssignedFilters`
- `GithubCodeScanningAlertFilters`
- `GithubSecretScanningAlertFilters`
- `GithubScanningAlertAssignedFilters`
- `GithubIssueAssignedFilters`
- `GithubIssueClosedFilters`
- `GithubIssueCommentCreatedFilters`
- `GithubIssueOpenedFilters`
- `GithubPullRequestClosedFilters`
- `GithubPullRequestMergedFilters`
- `GithubPullRequestOpenedFilters`
- `GithubPullRequestReadyForReviewFilters`
- `GithubPullRequestLabeledFilters`
- `GithubPullRequestReviewRequestedFilters`
- `GithubPullRequestReviewSubmittedFilters`
- `GithubPullRequestReviewThreadFilters`
- `GithubReleasePublishedFilters`
- `GithubPullRequestSynchronizeFilters`
- `GithubTemboPullRequestOpenedFilters`
- `GithubWorkflowRunFailedFilters`
- `GithubWorkflowRunCompletedFilters`
- `GithubCheckSuiteCompletedFilters`
- `GithubStatusFilters`
- `GithubPushFilters`
- `GitlabBotMergeRequestCommentFilters`
- `GitlabIssueClosedFilters`
- `GitlabIssueOpenedFilters`
- `GitlabIssueLabelAddedFilters`
- `GitlabIssueUpdatedFilters`
- `GitlabMergeRequestClosedFilters`
- `GitlabMergeRequestMergedFilters`
- `GitlabMergeRequestOpenedFilters`
- `GitlabMergeRequestUpdatedFilters`
- `GitlabMergeRequestReadyForReviewFilters`
- `GitlabPipelineFailedFilters`
- `GitlabRefCreatedFilters`
- `LinearIssueCreateFilters`
- `LinearIssueLabelAddedFilters`
- `LinearIssueStatusChangedFilters`
- `LinearIssueUpdatedFilters`
- `PagerDutyIncidentFilters`
- `MsTeamsChannelMessagePostedFilters`
- `SazabiIssueFilters`
- `SentryIssueCreatedFilters`
- `SentryIssueEventFilters`
- `SentryIssueChangedFilters`
- `SlackMessageReactionAddedFilters`
- `SlackMessageSentInChannelFilters`
- `EmptyTriggerFilters`
- `TriggerFilters`
- `GithubPullRequestClosedFiltersOutput`
- `GithubPullRequestMergedFiltersOutput`
- `GithubPullRequestOpenedFiltersOutput`
- `GithubPullRequestReadyForReviewFiltersOutput`
- `GithubPullRequestLabeledFiltersOutput`
- `GithubPullRequestReviewRequestedFiltersOutput`
- `GithubPullRequestReviewSubmittedFiltersOutput`
- `GithubPullRequestReviewThreadFiltersOutput`
- `GithubPullRequestSynchronizeFiltersOutput`
- `TriggerFiltersOutput`
- `AutomationState`
- `AutomationRunEventPayload`
