---
title: Configuration and environment
description: The environment variables a panel reads, the Laravel for Rust config sections it depends on, and Halogen's own config sections.
type: reference
related:
  - production/checklist
  - production/deployment
  - extending/plugin-reference
  - reference/commands
---

A panel is configured in Rust, on its builder: `Panel::new(..)` and the methods after it set the path, the renderer, the brand, the tenants and everything else. What changes between environments, such as keys, hosts and the debug switch, comes from environment variables, which Laravel for Rust reads into its config sections. This page lists the variables and sections that a panel reads.

## Environment variables

These are the variables your app sets anyway. The panel reads them through Laravel for Rust's configuration:

| Variable | What the panel does with it |
|---|---|
| `APP_NAME` | Names the panel, unless `Panel::brand_name` gives another: every page's title ends with it, as "Orders · Halogen Shop", and the brand shows it when the panel has no logo, or as the logo's text alternative. |
| `APP_KEY` | Encrypts the panel's cookies, its upload tokens and the secrets of the users' authenticator apps, and signs the URLs of private files. Changing it logs every user out, voids the uploads no save has taken, and leaves each authenticator app to be set up again. |
| `APP_URL` | Builds the links of password reset and verification emails and of the notifications of queued work. A panel without a `domain` answers on its host. Its host is the relying party of the users' passkeys, so a passkey signs in on that host alone. |
| `APP_ENV` | Outside `local` and `testing`, the `AdminPolicy::view_panel` that `halogen:install` writes admits nobody, `halogen:doctor` flags `any_user` and a `sync` default queue, and the dev-time MCP server offers no tool. |
| `APP_DEBUG` | When on, the toast of a failed write shows the error's message and where in the code it came from, and the panel reads its renderer's bundle from the renderer crate's `dist/` directory while that directory exists, for a frontend build that watches it. Set it to `false` in production. |
| `SESSION_DOMAIN` | With [tenant domains](../panels/tenant-domains.md), the parent domain of the panel's host and the tenants' hosts, as `.example.com`, so a login on the panel's host holds on each tenant's host. |
| `FILESYSTEM_DISK` | The default disk, which holds the panel's uploads until a save takes them, and its export and import files, unless `Panel::files_disk` names another. The panel refuses to boot on a public one. |
| `QUEUE_CONNECTION` | Where the panel's queued work runs: its emails, queued actions, exports, imports, broadcasts and notifications. A `sync` queue runs it inside the request. |
| `BROADCAST_CONNECTION`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Connect a panel that [broadcasts](../realtime-and-collaboration/set-up.md) to its Reverb server. The browser receives the key, host, port and scheme, never the secret. With `BROADCAST_CONNECTION=log`, or no key, the panel broadcasts nothing and its live lists poll every 15 seconds. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | The largest message a browser may send Reverb, 10,000 bytes unless set, which bounds each update of a [collaborative field](../realtime-and-collaboration/collaborative-editing.md). |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` and their `_CLIENT_SECRET` and `_REDIRECT_URI` | The OAuth apps of [social login](../users-and-access/social-login.md), named after each provider. The redirect URI ends in `{panel}/auth/{provider}/callback`. |
| `TMPDIR` | Where a queued export writes a workbook before it goes to the files disk |

[Production checklist](../production/checklist.md) gives the values each of these needs in production.

## Laravel for Rust's config sections

The panel reads these sections of the framework's configuration, which the variables above and your own code fill in:

| Section | Read for |
|---|---|
| `app` | The name, the URL, the environment, the debug switch and the base path, where the generators write and the panel finds the public directory |
| `filesystems` | The disks that `Panel::files_disk`, a field's `disk`, an export's and an import's `file_disk` name. The boot fails on a disk the section doesn't have, and on a public one unless `Panel::allow_public_files_disk` allows it. |
| `broadcasting` | The default connection, and Reverb's key, host and port for the browser |
| `social` | The OAuth clients of each social login provider. A provider without a client answers `404`. |
| `queue`, `mail`, `session` | The framework's own work: the jobs the panel dispatches, the emails it sends, and the session every panel route starts |

## Halogen's config sections

Halogen reads two sections of its own, each from environment variables, for what only a deploy can decide:

### `assistant`

[`Panel::assistant(Assistant::new())`](../ai-and-apis/assistant.md) reads the provider of the in-panel assistant from this section. Without a provider and a key, the assistant's route and button don't exist.

| Variable | Holds |
|---|---|
| `HALOGEN_ASSISTANT_PROVIDER` | The provider, such as `anthropic`, `openai`, `gemini`, `mistral`, `ollama` or `openai-compatible` |
| `HALOGEN_ASSISTANT_MODEL` | The model the provider runs |
| `HALOGEN_ASSISTANT_KEY` | The provider's API key |
| `HALOGEN_ASSISTANT_URL` | The provider's URL |

### `halogen.mcp.enterprise`

The one identity provider whose ID-JAG assertions the panel's OAuth server accepts, for [enterprise-managed authorization](../ai-and-apis/enterprise.md). With no issuer set, the grant is off and every assertion is refused.

| Variable | Holds |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | The identity provider's issuer, which an assertion's `iss` must match |
| `HALOGEN_MCP_IDP_JWKS_URI` | Where the provider publishes the keys that sign its assertions |
| `HALOGEN_MCP_IDP_ALGORITHMS` | The signing algorithms the panel accepts |
| `HALOGEN_MCP_IDP_TENANT` | For a multi-tenant issuer, the tenant an assertion's `tenant` claim must name |

## A plugin's config section

A [plugin](../extending/plugin-reference.md) names its settings as its `Config`, a struct that derives `laravel::config::Section`, so each environment sets them in `.env`:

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

The panel reads each plugin's section once the configuration is final, and refuses to boot while one isn't set, with the message under [A plugin's config section isn't set](boot-errors.md#a-plugins-config-section-isnt-set). A plugin in a crate of its own discovers its section from the crate's service provider.

## See also

- How-to: [Production checklist](../production/checklist.md)
- How-to: [Set up broadcasting](../realtime-and-collaboration/set-up.md)
- How-to: [Store uploads and files](../production/files.md)
- Reference: [`Plugin`](../extending/plugin-reference.md)
