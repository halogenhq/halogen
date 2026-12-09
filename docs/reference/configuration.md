---
title: Configuration and environment
description: Environment variables and configuration sections used by panels and plugins.
type: reference
related:
  - production/checklist
  - production/deployment
  - extending/plugin-reference
  - reference/commands
---

Panel builders define application behavior; environment variables supply deployment settings through Laravel for Rust's configuration sections.

## Environment variables

| Variable | Used for |
|---|---|
| `APP_NAME` | Default brand name and browser-title suffix. `Panel::brand_name` overrides it. The brand also supplies a logo's text alternative. |
| `APP_KEY` | Cookie and upload-token encryption, authenticator secrets and private-file signatures. Keep the key available for data encrypted with it. |
| `APP_URL` | Absolute links in reset and verification emails and queued-work notifications. Its host defines the passkey relying party. Set `Panel::domain` to restrict a panel to a host. |
| `APP_ENV` | Environment checks: the generated `AdminPolicy::view_panel` admits users only in `local` and `testing`; the doctor flags `any_user` and a synchronous default queue outside them. The dev-time MCP tools use the same environment restriction. |
| `APP_DEBUG` | Detailed failed-write toasts and renderer assets read from the crate's `dist/` directory when present. Set to `false` in production. |
| `SESSION_DOMAIN` | Cookie domain shared by the panel and [tenant domains](../panels/tenant-domains.md), such as `.example.com`. |
| `FILESYSTEM_DISK` | Default storage for temporary uploads and export and import files. `Panel::files_disk` selects another disk. Public storage requires an explicit opt-in. |
| `QUEUE_CONNECTION` | Connection for emails, queued actions, exports, imports, broadcasts and notifications. `sync` executes work during the request. |
| `BROADCAST_CONNECTION` | Connection used by a panel with [broadcasting](../realtime-and-collaboration/set-up.md). A `log` connection supplies no browser connection; live lists poll every 15 seconds. |
| `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Reverb connection settings. The browser receives key, host, port and scheme. The secret stays on the server. Without a key, live lists use polling. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Maximum browser message size, default 10,000 bytes, which limits [collaborative field](../realtime-and-collaboration/collaborative-editing.md) updates. |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` and each provider's `_CLIENT_SECRET` and `_REDIRECT_URI` | OAuth client settings for [social login](../users-and-access/social-login.md). The callback path is `{panel}/auth/{provider}/callback`. |
| `TMPDIR` | Temporary location for a queued workbook export before storage on the files disk. |

Use the [production checklist](../production/checklist.md) when setting deployment values.

## Laravel for Rust's config sections

| Section | Values read by the panel |
|---|---|
| `app` | Name, URL, environment, debug flag and base path for generated files and public assets |
| `filesystems` | Disks selected by the panel, file fields, exports and imports. Missing disks fail the boot check; public disks require `Panel::allow_public_files_disk`. |
| `broadcasting` | Default connection and the Reverb connection shared with the browser |
| `social` | Provider clients; a social provider without a configured client returns `404` |
| `queue` | Connections used by dispatched work |
| `mail` | Delivery settings for panel emails |
| `session` | Session settings for browser routes |

## Halogen's config sections

### `assistant`

[`Panel::assistant(Assistant::new())`](../ai-and-apis/assistant.md) reads these provider settings. The assistant has no button or route without a configured provider and key.

| Variable | Holds |
|---|---|
| `HALOGEN_ASSISTANT_PROVIDER` | The provider, such as `anthropic`, `openai`, `gemini`, `mistral`, `ollama` or `openai-compatible` |
| `HALOGEN_ASSISTANT_MODEL` | The model the provider runs |
| `HALOGEN_ASSISTANT_KEY` | The provider's API key |
| `HALOGEN_ASSISTANT_URL` | The provider's URL |

### `halogen.mcp.enterprise`

This section identifies the trusted identity provider for [enterprise-managed authorization](../ai-and-apis/enterprise.md). Without an issuer, the ID-JAG grant is disabled.

| Variable | Value |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Trusted issuer; assertions must have this `iss` |
| `HALOGEN_MCP_IDP_JWKS_URI` | HTTPS URL of the provider's public JWK set |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Comma-separated asymmetric signing algorithms; defaults to `RS256,ES256` |
| `HALOGEN_MCP_IDP_TENANT` | Required `tenant` claim for a multi-tenant issuer |

## A plugin's config section

A [plugin](../extending/plugin-reference.md) declares a `Config` type deriving `laravel::config::Section`. Its fields bind environment variables:

```rust,standalone_crate {title="src/admin/plugins/reviews.rs"}
use laravel::config::Section;

/// The settings of the shop's reviews plugin.
#[derive(Clone, Section)]
pub struct ReviewsConfig {
    /// How many reviews a product's page lists.
    #[env("REVIEWS_PER_PAGE", default = 20)]
    pub per_page: u32,
}
# fn main() {}
```

Plugin configuration is read after application configuration is finalized. A plugin crate discovers its section through its service provider. An absent section fails the boot check with [A plugin's config section isn't set](boot-errors.md#a-plugins-config-section-isnt-set).

[Store uploads and files](../production/files.md) covers disk selection. [Set up broadcasting](../realtime-and-collaboration/set-up.md) covers Reverb, and the [plugin reference](../extending/plugin-reference.md) describes configuration registration.
