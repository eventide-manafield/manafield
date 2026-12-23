# ADR-0015 — Optional Capability requirements

- **Core and CLI implemented** · 2026-12-23 · Application fallback and Manage UI are separate work
- [Korean decision record and acceptance tests](../../kr/adr/0015-optional-capability-requirements.md)
- Related decisions include [ADR-0010](0010-capability-dependency-resolution.md), [ADR-0014](0014-instance-working-release.md) and [ADR-0011](0011-official-web-shell.md).

## Decision

Let the consumer mark a Requirement slot as optional. When the provider is absent, the consumer keeps its base functionality and readiness. Pinboard and Wiki each need their own database allocation. Pinboard can save entries without Wiki. A configured, available Wiki lets authorized users request a wiki edit from Pinboard.

Example fragment of the Pinboard descriptor, using proposed Wiki and session contract IDs. The existing OAuth2 contract does not imply session verification.

```json
{
  "requires": {
    "capabilities": {
      "state": { "id": "database.postgresql", "version": "^1.0.0" },
      "account": { "id": "manafield.identity.session", "version": "^1.0.0" },
      "wiki":  { "id": "manafield.wiki.revision", "version": "^1.0.0", "optional": true }
    }
  }
}
```

Wiki consumes the same Account session contract as an optional dependency.

```json
{
  "requires": {
    "capabilities": {
      "state": { "id": "database.postgresql", "version": "^1.0.0" },
      "account": { "id": "manafield.identity.session", "version": "^1.0.0", "optional": true }
    }
  }
}
```

The field accepts only booleans. Omission means required. Omit false and preserve true in JSON and MessagePack responses. The provider still declares an ID and an exact version. Module and Resource providers follow the same rules. Instance configuration selects targets and cannot weaken a required slot.

## Resolution

Discovery may list candidates. Even one compatible candidate leaves an unbound slot unbound. BOUND records an explicit target selection. Deployment checks whether it can apply that selection. The consumer checks availability and permissions at runtime.

| Condition | Required | Optional |
| --- | --- | --- |
| No binding | Fail before deployment | Normal. Hide the feature without logging, provisioning or polling |
| Target missing, disabled or offering the wrong Capability ID | Fail before deployment | Diagnose for the operator and omit the slot |
| Same ID, version outside range | Warn and continue | Warn and continue |
| Ready and authorized | Enable base functionality | Show the integration |
| Runtime outage | Fail readiness and affected operations | Suspend only the integration and preserve readiness |

Recheck a configured target after an outage. Never switch providers automatically or replay private data. Optional slots introduce no startup waits. Malformed descriptors, unknown slots, duplicate instance IDs and empty target strings remain errors.

## Responsibilities and rollout

- Registry validates and preserves declarations independently of provider registration order. Existing descriptors keep their wire format. Check existing installations for missing required bindings before enforcing the new rules.
- Validate instance structure first. Once the release's descriptors and resource contracts are available, use one resolver across the CLI and Jenkins before allocation or execution. Verify pre-staged artifacts against the same result. An unreadable consumer descriptor cannot establish optionality.
- Preserve explicit selections in the working copy and immutable release. Pass only applicable bindings to provisioning and runtime. Omitted slots leave no target variable, endpoint, credential or mount. Preserve durable data. Reevaluate excluded slots at the next deployment.
- The [manifest-aware plan](../cli.md) retains configured targets, applied bindings and diagnostics. Manage receives only applied bindings in its existing snapshot format. Displaying the difference is a separate UI task. Update Registry, tooling and Manage before publishing manifests using the field. Older readers may silently drop it.
- For web deployments, each module serves its own pages behind an instance-assigned route and ingress. Pinboard and Wiki must work without Web Shell. Enforce authentication for private content. Saving an entry never waits for Wiki or sends it any text. Only an explicit user request may transfer an approved excerpt.


## Account availability

Pinboard requires Account. Reject a deployment with Pinboard enabled and no Account binding. During a service outage Pinboard fails readiness and blocks reads and writes. A missing or expired user session alone leaves the service ready. Only the authenticated home owner can access entries.

Wiki remains ready with its database alone. If Account is missing, down or cannot validate a session, only currently public documents with an active published revision are readable. Lists, search, links, previews, direct requests and APIs all use that revision. Never substitute the latest edit. An empty catalogue is valid. Withdrawal or narrower visibility removes the published content from public results.

Require current authentication and authorization for private content, history, sources, drafts and all mutations, including requests from already open editors. Revalidate after recovery without replaying failed writes. Test with published v2, unpublished v3 and a withdrawn page, both during an outage and with Wiki deployed alone.
