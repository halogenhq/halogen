---
title: Configuration
description: Look up environment variables, provider defaults, plugin settings and optional server capabilities.
type: reference
related:
  - panels/configuration
  - reference/commands
  - reference/databases
  - test-and-deploy/deployment
  - integrations/assistant
---

Set [panel options](../panels/configuration.md) in code. Check the values Laravel resolved with :rust[`laravel::config()`]:go[`config.From(ctx)`] and restart web processes and workers after environment changes.

## Environment variables

| Variable | Effect |
|---|---|
| `APP_NAME` | Default brand. Override with :rust[`brand_name`]:go[`BrandName`]. |
| `APP_ENV` | Set `production` for deployment. Generated access and coding tools expect `local` or `testing`. |
| `APP_DEBUG` | Use `false` in production. |
| `APP_KEY` | Share across instances for cookies and encrypted data. |
| `APP_URL` | Public origin for mail and passkeys. Restrict the panel's host with :rust[`domain`]:go[`Domain`]. |
| `APP_BASE_PATH` | Application directory for files. |
| `DATABASE_URL` | [Connection and dialect](databases.md). |
| `SESSION_DRIVER`, `SESSION_LIFETIME` | Use server storage such as `database`. Idle timeout defaults to 120 minutes. |
| `SESSION_SECURE_COOKIE` | Set `true` for HTTPS. |
| `SESSION_DOMAIN` | Share a domain such as `.example.com` across tenant hosts. |
| `CACHE_STORE` | Shared throttles and locks. |
| `FILESYSTEM_DISK` | Private working storage. Override with :rust[`files_disk`]:go[`FilesDisk`]. Public disks require :rust[`allow_public_files_disk`]:go[`AllowPublicFilesDisk`]. |
| `QUEUE_CONNECTION` | Worker connection. `sync` runs jobs during requests. |
| `BROADCAST_CONNECTION` | Use `reverb` for [live updates](../panels/realtime.md). |
| `REVERB_APP_ID`, `REVERB_APP_SECRET` | Server credentials. |
| `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Browser connection. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Client message limit, 10,000 bytes by default. |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` | Pair with each provider's `_CLIENT_SECRET` for [social login](../users-and-access/social-login.md). |

:rust[`TMPDIR` selects temporary storage for workbooks.]

### Resolved settings

| Section | Usage |
|---|---|
| :rust[`app`]:go[`App`] | Brand, links and environment |
| :rust[`session`]:go[`Session`] | Browser sessions |
| :rust[`database`, `cache`]:go[`Database`, `Cache`] | Queries, throttles and locks |
| :rust[`filesystems`]:go[`Filesystems`] | Disks and working storage |
| :rust[`broadcasting`]:go[`Broadcasting`, `Reverb`] | Live updates |
| :rust[`social`]:go[`Social`] | Sign-in clients |
| :rust[`queue`]:go[`Queue`] | Background jobs |
| :rust[`mail`]:go[`Mail`] | Message delivery |

## Assistant and enterprise access

Unset `AI_PROVIDER` disables the environment provider. Override with :rust[`Assistant::provider` or `provider_with`]:go[`Provider` or `ProviderFunc`].

| `AI_PROVIDER` | Required | Overrides | Default model |
|---|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | `OLLAMA_URL` (default `http://localhost:11434/v1`), `OLLAMA_API_KEY` | None |

### Enterprise authorization

| Variable | Effect |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Enables [enterprise authorization](../integrations/oauth.md#enterprise). Match the issuer to `iss`. |
| `HALOGEN_MCP_IDP_JWKS_URI` | Required HTTPS address of the issuer's public keys. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Comma-separated algorithms, default `RS256,ES256`. |
| `HALOGEN_MCP_IDP_TENANT` | Requires a particular `tenant` claim when set. |

## Plugin settings

Shop reads `STOCK_ALERTS_THRESHOLD` as a positive stock level, default 10.

::include[../../rust/examples/shop/docs/reference/src/configuration.rs#reference/configuration/1]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#reference/configuration/1]{meta='title="admin/plugins/stock_alerts.go"'}

:::rust
The application discovers local sections. A plugin crate discovers its section in its provider. Use `type Config = ()` without settings.
:::

:::go
`Install` registers settings once per application. Read `laravel.ServicesOf[*Settings](ctx).Threshold`.
:::

## Optional features

Select the [database driver](databases.md) in the application.

:::rust
Use `default-features = false` to select individual Cargo features.

| Feature | Default | Enables |
|---|---|---|
| `xlsx` | On | `Xlsx` exports and workbook imports alongside CSV with `rust_xlsxwriter` and `calamine` |
| `generators` | On | Installation, stubs and generators with `syn` and `proc-macro2` |
| `passkeys` | On | `PasskeyAuthentication` and `passkey_login` with `webauthn-rs` |
| `search` | Off | `search_engine` for `#[model(searchable)]` |
| `dev-mcp` | Off | `halogen:mcp`, macro support and `DevMcp` |
| `contract-checks` | Off | Response validation in tests |
| `testing` | Off | `FakeIdentityProvider` and, with passkeys, `FakeAuthenticator` |

Keep the last two in dev-dependencies.

| Crate | Features |
|---|---|
| `halogen-react` | None |
| `halogen-schema` | None |
| `halogen-macros` | `dev-mcp`, enabled through `halogen` |

Inspect gated APIs with `cargo doc --open -p halogen --features search,testing`.
:::

:::go
| Capability | Registration |
|---|---|
| Commands | `console.New[models.User]()` in `laravel.Options.Packages` |
| Export | `Export` defaults to CSV. Give `Formats` `export.CSV{}` and `xlsx.Workbook{}` from `export/xlsx` for both formats. |
| Import | `Import` reads CSV. `WorkbookImports(xlsx.Reader{})` from `imports/xlsx` adds first-sheet support panel-wide. |
| Search | `SearchMode(schema.SearchModeEngine)` and `laravel.Options.Searchable` |
| Second factors | Profile, `MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().App(...))` and optional `PasskeyLogin` |
| AI | `ai.NewAccessTokens`, `ai.NewOAuthServer` and the `mcp` server |
| Agent tools | `halogen_dev_mcp` build tag |
| Contract checks | `halogentest` validates props, flash and errors. |
| Test fakes | `halogentest.NewFakeIdentityProvider` and `halogentest.NewFakeAuthenticator` |

Omit both workbook packages to exclude excelize. Check imports with `go list -deps .`. `Renderer(react.New())` serves the embedded bundle. `schema.Contract()` exposes the contract.
:::
