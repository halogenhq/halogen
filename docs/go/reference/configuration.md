---
title: Configuration and environment
description: Find the environment variables and Go settings that control panel requests, workers, the assistant, enterprise authorization and plugins.
type: reference
related:
  - test-and-deploy/deployment
  - integrations/assistant
  - integrations/oauth
  - extending/build-a-plugin
prerequisites:
  - panels/configuration
---

Use [panel settings](../../panels/configuration.md) for choices that vary by panel and Laravel Go's [configuration](https://laravel.com/go/docs/0.x/configuration) for values shared across the application.

## Environment variables

| Variable | What to set |
|---|---|
| `APP_NAME` | The default brand and page title suffix. Override it with `Panel.BrandName`. |
| `APP_ENV`, `APP_DEBUG` | Use `production` and `false` for a release. The generated admission rule and [development tools](../getting-started/coding-agents.md) allow only `local` and `testing`. |
| `APP_KEY` | Share one key across instances. It protects cookies, upload tokens, signed URLs and stored authenticator secrets. |
| `APP_URL` | The public HTTPS origin for links in mail and notifications. Its host matters for [passkeys](../../users-and-access/mfa.md#offer-passkeys). |
| `APP_BASE_PATH` | The application directory if you start the binary elsewhere. |
| `DATABASE_URL` | A connection for a [driver](databases.md) you register in `laravel.Options.Drivers`. |
| `SESSION_DRIVER`, `SESSION_LIFETIME` | Use a server-side store such as `database`. The idle timeout defaults to 120 minutes. |
| `SESSION_SECURE_COOKIE`, `SESSION_DOMAIN` | Set the first to `true` for HTTPS. Set the second to a shared parent such as `.example.com` for [tenant subdomains](../../users-and-access/tenant-pages.md#domains). |
| `CACHE_STORE` | A store shared by the servers for throttling and session locks. |
| `FILESYSTEM_DISK` | Private storage for uploads, imports and exports. Override it with `Panel.FilesDisk`. |
| `QUEUE_CONNECTION` | A connection your [workers](../../test-and-deploy/workers.md) consume. With `sync`, jobs run in the request. |
| `BROADCAST_CONNECTION` | Use `reverb` for [live updates](../../panels/realtime.md#production). |
| `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | The browser needs the key, host, port and scheme. Keep the secret on the server. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Reverb's limit for a client message, in bytes. The default is 10,000. |
| `GOOGLE_CLIENT_ID`, `GITHUB_CLIENT_ID`, `MICROSOFT_CLIENT_ID` | Pair each [social login](../../users-and-access/social-login.md) client with its provider's `_CLIENT_SECRET`. |

## Laravel's config sections

If the panel reads an unexpected value, check the resolved settings in `config.From(ctx)`. Restart the web process and workers after changing their environment.

| Field | What uses it |
|---|---|
| `App`, `Session` | Branding, absolute links, the application environment and browser sessions |
| `Database`, `Cache` | Resource queries, throttling and locks |
| `Filesystems` | File fields and working storage. A missing disk stops registration. A public working disk requires `AllowPublicFilesDisk`. |
| `Queue`, `Mail` | Background work and mail delivery |
| `Broadcasting`, `Reverb` | The broadcast connection and browser settings |
| `Social` | The provider credentials for sign-in |

## Halogen's config sections

### Assistant provider

With the default [assistant](../../integrations/assistant.md) configuration, leaving `AI_PROVIDER` empty keeps the assistant off. An API key alone can't enable it.

| `AI_PROVIDER` | Required | Optional | Default model |
|---|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `ANTHROPIC_MODEL`, `ANTHROPIC_BASE_URL` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `OPENAI_MODEL`, `OPENAI_BASE_URL` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | `OLLAMA_URL`, `OLLAMA_API_KEY` | Supply the model name. |

`OLLAMA_URL` defaults to `http://localhost:11434/v1`. [Run the doctor](../../test-and-deploy/doctor.md) to find an unknown provider or a missing required value. To override the environment, [choose a provider](../../integrations/assistant.md#providers) with `Assistant.Provider` for the panel or `ProviderFunc` for each user.

### Enterprise identity provider

Leave `HALOGEN_MCP_IDP_ISSUER` empty to disable [enterprise authorization](../../integrations/oauth.md#enterprise). A panel that serves OAuth checks the provider settings at registration.

| Variable | Meaning |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | The issuer that must match the assertion's `iss` |
| `HALOGEN_MCP_IDP_JWKS_URI` | The public HTTPS URL of the issuer's JWK set. An issuer without this URL stops registration. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | A comma-separated list of asymmetric algorithms, defaulting to `RS256,ES256` |
| `HALOGEN_MCP_IDP_TENANT` | The required `tenant` claim if several organizations share the issuer |

## A plugin's config section

Read deployment settings in [the plugin's installer](../../extending/build-a-plugin.md). Halogen calls `Install` once per application. Shop's Stock alerts plugin registers a `*Settings` service with a default threshold of ten units.

::include[../../../go/examples/shop/admin/plugins/stock_alerts.go#reference/configuration/1]{meta='title="admin/plugins/stock_alerts.go"'}

Handlers read `laravel.ServicesOf[*Settings](ctx).Threshold`. With `STOCK_ALERTS_THRESHOLD=0`, `laravel.New` returns an error containing this message.

```text
STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10
```

Set a positive threshold or remove the override. Choose where the notice appears [on each panel](../../extending/plugins.md#two-places-for-settings).

## See also

- [Production checklist](../../test-and-deploy/deployment.md#checklist) covers release checks.
- [Deploy a panel](../../test-and-deploy/deployment.md) explains how to configure the server.
- [Test extensions](../../test-and-deploy/test-extensions.md) covers plugin tests.
