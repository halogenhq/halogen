---
title: One panel, three doors
description: How a panel's pages, its MCP server and its HTTP API reach the same handlers, policies, validation and log, and where the three differ.
type: concept
related:
  - ai-and-apis/mcp-server
  - ai-and-apis/http-api
  - ai-and-apis/access
  - core-concepts/writes
  - testing/ai-and-api
prerequisites:
  - core-concepts/authorization
roadmap: [P55, P59]
---

A panel's records can be reached three ways: through its pages in a browser, through its MCP server by an AI client such as Claude, and through its HTTP API by a script. Each is a door into the same building. Behind every door are the same resource handlers, so a policy, a scope, a validation rule or a hook you write once holds for all three. This page explains what the doors share, where they differ, and why Halogen builds them this way.

## The three doors

| | The pages | The MCP server | The HTTP API |
|---|---|---|---|
| Who uses it | People, in a browser | AI clients acting for a user | Scripts and services acting for a user |
| Where | `/admin/...` | `/admin/mcp` | `/admin/api/...` |
| How it signs in | The session, after the login page | A personal access token or OAuth 2.1, as the user | A personal access token or OAuth 2.1, as the user |
| Turned on with | Every panel, unless `Panel::without_ui()` | `Panel::mcp(Mcp::new())` | `Panel::api(Api::new())` |
| What a resource exposes by default | Everything it declares | Reads, under the policies | Nothing |
| How a delete is confirmed | The panel's confirmation modal | The client asks the user, through MCP elicitation | The request itself, with an `If-Match` precondition on the record's version |
| How errors read | Field errors and toasts | Tool errors that name each field | `application/problem+json`, one entry per failed input |

## Opening the doors

A panel opts in to each door, and each resource opts in to what it exposes through it:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;
use halogen::mcp::Mcp;
use halogen_react::React;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .mcp(Mcp::new())
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
```

Shop lets an AI client read the orders and ship them, a script read them, and keeps its customers' personal data away from both:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;
use halogen::mcp::McpAccess;

use crate::admin::actions::MarkAsShipped;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn mcp() -> McpAccess<Self> {
        McpAccess::read()
            .action::<MarkAsShipped>()
            .description("The customers' orders, which the team ships.")
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    // form, table and record_actions as in the rest of Shop
}
```

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn mcp() -> McpAccess<Self> {
        McpAccess::none()
    }

    // form and table as in the rest of Shop
}
```

`mcp` and `api` sit in each resource's `#[halogen::resource]` impl, beside `form` and `table`.

## What every door shares

Whichever door a request comes through, it reaches the resource's own handlers, and they run the same checks:

- **The user.** An AI client or a script signs in as a user of the panel, never as a service account. Everything it does is something that user could do.
- **The policies, and only narrower.** What a call may do is the intersection of the user's policies, the credential's scopes (`read`, `write`, `delete` and `actions`, optionally per resource) and what the resource exposes through that door. A token narrows what the user may do, and nothing widens it.
- **The scope.** A record outside the user's `query` scope or tenant is "not found" through every door, as it is a `404` on the pages. In a panel with tenants, the MCP server and the API answer under the tenant's path, `/admin/{tenant}/mcp` and `/admin/{tenant}/api/...`, with the same membership check.
- **The projection.** Lists carry the table's columns and single records the View page's, narrowed by `visible_to`. `.without_fields([..])` keeps a field that the user may see away from one door. `PasswordHash` values, hidden fields and undeclared columns never leave the server.
- **The write path.** Creates, updates, deletes and actions run [the life of a write](writes.md): validation, hooks, the transaction, the version check and the write events.
- **The log.** Each write event carries its origin, so the activity log reads "Sam Rivera via Claude" or "via the API" beside a change made through those doors.
- **The limits.** Each door is throttled per credential and per user, with a smaller limit for writes, and a refused call dispatches the same security event as a refused page.

## Where the doors differ

**What's exposed by default.** The pages show what a resource declares. MCP lets an AI client describe, list, read and search every resource under its policies, because a user consents to each client with its scopes, and writes are opt-in per resource and per action. The API exposes nothing until a resource opts in, because an API route has no per-client consent.

**How destructive work is confirmed.** On the pages, an action that requires confirmation opens a modal. Through MCP, a delete or a destructive action answers first with a request for the user's confirmation, signed and bound to the user, the tool and its arguments; only the retried call with the user's acceptance runs. A client without form elicitation sends the user to the panel's own confirmation modal through a link, and the action runs there. A client that can do neither is refused.

**How stale writes are caught.** The pages send the version the form loaded. An MCP client sends the version token that `get-record` returned. An API client sends `If-Match` with the record's `ETag`: without it, an update answers `428 Precondition Required`, and with a stale one `412 Precondition Failed` with the current representation. In each case, a stale write writes nothing.

**What the client sees of records.** Record content is data, never instructions: an MCP result marks record values as untrusted application data, tool descriptions come only from your code and labels, and no tool runs SQL, code or a URL that a model supplies.

A panel can also open only the machine doors: `Panel::without_ui()` boots a panel with no pages, login or assets, serving its API, its MCP server or both.

## Why it works this way

**One implementation.** A second implementation of the panel's reads and writes for AI clients or scripts would drift from the policies, projection and validation of the pages. Every fix, and every finding of a security review, would have to be made twice. As doors into the same handlers, the pages, the MCP server and the API share each fix.

**A few generic tools.** The MCP server offers eight resource tools whatever the panel's size: `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. `describe-resources` gives the model each resource's fields, filters and actions on demand, with JSON Schemas generated from the typed forms. The same tools serve a panel of any size. The `render-view` tool composes a screen from the [closed catalog](../ai-and-apis/assistant.md#open-a-composed-screen), resolved under the same access checks.

**HTTP's own standards for the API.** Preconditions are RFC 9110's `If-Match` and `412`, errors RFC 9457's problem details, and the description an OpenAPI 3.1 document generated from the same schemas as the MCP tools. Any HTTP client understands them without a Halogen convention.

**Exposure never follows from another door.** Being on the pages doesn't put a resource in the API, and being readable through MCP doesn't either. Each door is opened on purpose.

:::note[Coming from Filament]
Filament leaves APIs and AI access to plugins or to your own routes, each with its own authorization. In Halogen they are part of the panel, so the policies on your resources already govern them.
:::

## See also

- How-to: [Serve an MCP server](../ai-and-apis/mcp-server.md)
- How-to: [Serve an HTTP API](../ai-and-apis/http-api.md)
- How-to: [Give AI clients access](../ai-and-apis/access.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
