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

You choose the panel's behavior in Rust, and the deployment supplies its settings through Laravel Rust's configuration sections and the environment.

## Environment variables

Keep credentials in the deployment's environment. Review the [production checklist](../../test-and-deploy/deployment.md#checklist) when you change a value that the web application and the workers share.

| Variable | Where it takes effect |
|---|---|
| `APP_NAME` | The default brand, the browser title's suffix and the logo's alternative text. `Panel::brand_name` replaces it in the panel. |
| `APP_KEY` | Cookie and upload token encryption, authenticator secrets and private file signatures. Keep every key that encrypted stored data. |
| `APP_URL` | Absolute links in reset, verification and notification messages. Its host is the passkeys' relying party. `Panel::domain` restricts the panel's own host. |
| `APP_ENV` | The generated admission rule and the development server's tools allow `local` and `testing` alone. Elsewhere `halogen:doctor` flags `any_user`, a `sync` default queue and sessions in a cookie. |
| `APP_DEBUG` | Detailed failure toasts, and the renderer's assets from the crate's `dist/` when it has them. Set it to `false` in production. |
| `DATABASE_URL` | The connection of the [driver that the application compiles in](databases.md). |
| `SESSION_DRIVER` | Where sessions live. A cookie holds 4 KB at most, so what a write flashes can be lost, and `halogen:doctor` asks for a server-side store, such as `database`, outside development. |
| `SESSION_DOMAIN` | The cookie domain of the panel and its [tenant hosts](../../users-and-access/tenant-pages.md), such as `.example.com`. |
| `FILESYSTEM_DISK` | The working storage of uploads, imports and exports. `Panel::files_disk` replaces it. |
| `QUEUE_CONNECTION` | Mail, actions, exports, imports, broadcasts and notifications. With `sync`, jobs run during the request. |
| `BROADCAST_CONNECTION` | [Broadcast delivery](../../panels/realtime.md#set-up). With `log`, live lists poll every 15 seconds. |
| `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | The browser receives the key, host, port and scheme, and the secret stays on the server. Without a key, live lists poll. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | The size of a browser message in bytes, 10,000 by default, which also bounds [collaborative updates](../../panels/collaboration.md#collaborative-editing). |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` | Each pairs with its provider's `_CLIENT_SECRET` for [social login](../../users-and-access/social-login.md). The panel names its own callback, `{panel}/auth/{provider}/callback`. |
| `TMPDIR` | Temporary workbook files, before a queued export moves them to the files disk. |

## Laravel's config sections

The panel reads the application's finished configuration. When an environment change has no effect, check the section that supplies the value.

| Section | What the panel reads |
|---|---|
| `app` | The name, URL, environment, debug mode, and the base path of public assets and generated files |
| `filesystems` | The disks of file fields and of working storage |
| `broadcasting` | The default connection and the client settings for Reverb |
| `social` | The login clients. A provider without a client answers `404`. |
| `queue` | The connections of dispatched work |
| `mail` | The delivery of the panel's messages |
| `session` | The session settings of browser visits |

A selected disk that doesn't exist stops the boot. A public disk for working files needs `Panel::allow_public_files_disk`.

## Halogen's config sections

### Assistant provider

The [assistant](../../integrations/assistant.md) reads its provider from the environment, under the names that Laravel's AI SDK reads. With `AI_PROVIDER` unset, the assistant is off, even where a key is present, so an application that keeps a key for its own use never sends the panel's data by accident.

| `AI_PROVIDER` | Reads | Model unless set |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY`, `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY`, `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_URL`, `OLLAMA_MODEL`, `OLLAMA_API_KEY` | None: name one |

`OLLAMA_URL` is `http://localhost:11434/v1` unless set. A value that names none of the three, or a provider without its key or model, is a problem that `halogen:doctor` reports, and the assistant can't answer until it's fixed. `Assistant::provider` and `provider_with` replace the environment's provider in code. [Choose the assistant's provider](../../integrations/assistant.md#providers) covers a provider for each user, a compatible endpoint and one of your own.

### Enterprise identity provider

The `halogen.mcp.enterprise` section configures [enterprise authorization](../../integrations/oauth.md#enterprise). Without an issuer, the ID-JAG grant is off. A panel with an OAuth server fails to boot when the section is misconfigured, such as an issuer without its key set's URL.

| Variable | Value |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | The trusted issuer, which an assertion's `iss` must match |
| `HALOGEN_MCP_IDP_JWKS_URI` | The public HTTPS URL of the issuer's JWK set |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Asymmetric algorithms, apart by commas, `RS256,ES256` by default |
| `HALOGEN_MCP_IDP_TENANT` | The `tenant` claim that an assertion must carry, for a multi-tenant issuer |

## A plugin's config section

A plugin reads its settings from a section of its own. Import `laravel::config::Section` and derive it beside `Clone`. The reviews plugin reads `REVIEWS_PER_PAGE` into a `u32`, 20 reviews a product page unless set.

::include[../../../rust/examples/shop/docs/reference/src/configuration.rs#reference/configuration/1]{meta='title="src/admin/plugins/reviews.rs"'}

A plugin in the application's crate has its section discovered with the application's. A plugin crate discovers its own in its service provider. A panel whose plugin's section isn't set fails to boot with a [plugin boot error](boot-configuration.md#a-plugins-config-section-isnt-set), and a plugin with `type Config = ()` needs no section.

## See also

- How-to: [Deploy a panel](../../test-and-deploy/deployment.md)
- Testing: [Set up tests](../../test-and-deploy/set-up-tests.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
