---
title: Configuration and environment
description: Look up deployment environment values, framework sections and plugin configuration.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Choose panel behavior in Rust and supply deployment settings through Laravel for Rust's configuration sections.

## Environment variables

Keep credentials in the deployment environment. Review the [release checklist](../deployment/checklist.md) when changing a value shared by the web application and workers.

| Variable | Where it takes effect |
|---|---|
| `APP_NAME` | Default brand, browser title suffix and logo alternative text. Override the brand with `Panel::brand_name`. |
| `APP_KEY` | Cookie and upload token encryption, authenticator secrets and private file signatures. Retain access to keys used for stored data. |
| `APP_URL` | Absolute reset, verification and notification links. Its host identifies the passkey relying party. Use `Panel::domain` to restrict the panel host. |
| `APP_ENV` | The generated admission rule and development MCP tools allow `local` and `testing`. Elsewhere the doctor flags `any_user` and a synchronous default queue. |
| `APP_DEBUG` | Detailed failure toasts and renderer assets from the crate's `dist/` when present. Set it to `false` in production. |
| `DATABASE_URL` | Connection for the [driver compiled into the application](databases.md). |
| `SESSION_DOMAIN` | Cookie domain for the panel and [tenant hosts](../tenancy/domains.md), for example `.example.com`. |
| `FILESYSTEM_DISK` | Working storage for uploads, imports and exports. Override it with `Panel::files_disk`. |
| `QUEUE_CONNECTION` | Mail, actions, exports, imports, broadcasts and notifications. With `sync`, jobs run during the request. |
| `BROADCAST_CONNECTION` | [Broadcast delivery](../realtime/set-up.md). With `log`, live lists poll every 15 seconds. |
| `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | The browser receives the key, host, port and scheme. Keep the secret on the server. Without a key, live lists poll. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Browser message limit in bytes. The default of 10,000 also bounds [collaborative updates](../realtime/collaborative-editing.md). |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` | Pair each with its provider's `_CLIENT_SECRET` for [social login](../users-and-access/social-login.md). The panel names its own callback, `{panel}/auth/{provider}/callback`. |
| `TMPDIR` | Temporary workbook files before a queued export moves them to the files disk. |

## Laravel for Rust's config sections

The panel reads the finalized application configuration. When an environment change has no effect, check the section that supplies the value.

| Section | Panel use |
|---|---|
| `app` | Name, URL, environment, debug mode and base path for public assets and generated files |
| `filesystems` | Disks selected for file fields and working storage |
| `broadcasting` | Default connection and client settings for Reverb |
| `social` | Login clients. A provider without a client returns `404`. |
| `queue` | Connections for dispatched work |
| `mail` | Delivery of panel messages |
| `session` | Session settings for browser visits |

A missing selected disk stops boot. Using a public disk for working files requires `Panel::allow_public_files_disk`.

## Halogen's config sections

### Assistant provider

The [assistant](../integrations/assistant.md) reads its provider from the environment, under the names that Laravel's AI SDK reads. With `AI_PROVIDER` unset, the assistant is off, even where a key is present, so an application that keeps a key for its own use never sends the panel's data by accident. [Providers](../integrations/providers.md) covers a provider per tenant, a compatible endpoint and one of your own.

| `AI_PROVIDER` | Reads | Model unless set |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: name one |

### Enterprise identity provider

The `halogen.mcp.enterprise` section configures [enterprise authorization](../integrations/enterprise.md). Omitting the issuer disables the ID-JAG grant.

| Variable | Value |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Trusted issuer that must match `iss` |
| `HALOGEN_MCP_IDP_JWKS_URI` | Public HTTPS URL for the issuer's JWK set |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Comma-separated asymmetric algorithms, default `RS256,ES256` |
| `HALOGEN_MCP_IDP_TENANT` | Required `tenant` claim when restricting a multi-tenant issuer |

## A plugin's config section

Import `laravel::config::Section` and derive it alongside `Clone`. The reviews plugin reads `REVIEWS_PER_PAGE` into a `u32` and defaults to 20 reviews per product page.

::include[../../../rust/examples/shop/docs/reference/src/configuration.rs#reference/configuration/1]{meta='title="src/admin/plugins/reviews.rs"'}

Register the section through the plugin provider so the panel can read it from the application configuration. A missing section causes a [plugin boot error](boot-configuration.md).

## See also

- **How-to** [Deploy a panel](../deployment/deployment.md)
- **Testing** [Set up tests](../testing/set-up.md)
- **Explanation** [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
