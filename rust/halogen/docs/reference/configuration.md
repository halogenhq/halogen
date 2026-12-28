# Configuration

Look up the environment variables a panel reads, and the features you may turn on or leave out.

## Introduction

This page lists the environment variables of a panel. Use them for what differs between your computer and your server, such as a password. Everything else, such as pages and colors, goes in the [panel's methods](panel-methods.md).

Laravel reads most of these variables, and the panel uses the result. A plugin may [read variables of its own](#settings-of-a-plugin).

You may keep them in the `.env` file on your computer. After a change, restart your web server and your queue workers.

## Application

| Variable | Does |
|---|---|
| `APP_NAME` | Names your application. The panel shows it unless you set `brand_name`. |
| `APP_ENV` | Says where the application runs. Use `production` on your server. A few tools for developers only work with `local` or `testing`. |
| `APP_DEBUG` | Shows the details of an error. Use `false` in production. |
| `APP_KEY` | Encrypts cookies and secrets. Every server needs the same key. |
| `APP_PREVIOUS_KEYS` | Lists older keys, separated by commas, so that you can change `APP_KEY`. |
| `APP_URL` | Gives your public address. Emails and passkeys use it. |
| `APP_BASE_PATH` | Gives your application's directory, if your server starts it from another one. |
| `DATABASE_URL` | Connects to [your database](databases.md). |

`MAIL_LOGO_URL` is the address of the [logo in your emails](../panels/appearance.md#setting-the-logo-of-emails). Without it, they show `APP_NAME`.

To [draw pages on the server](../production/performance.md#server-rendering), set `INERTIA_SSR` to `true`. The panel also needs `ssr`, and the script from `halogen:ssr` has to run.

`APP_URL` doesn't limit where the panel answers. To give the panel an address of its own, use the `domain` method.

Exports to Excel write a temporary file. If the usual directory is full or read-only, choose another with `TMPDIR`.

## Sessions and cache

| Variable | Does |
|---|---|
| `SESSION_DRIVER` | Chooses where sessions are kept. Use one on the server, such as `database`. |
| `SESSION_LIFETIME` | Ends a session after this many minutes without use. The default is 120. |
| `SESSION_SECURE_COOKIE` | Set it to `true` to send the cookie over HTTPS only. |
| `SESSION_DOMAIN` | Shares a login between subdomains, as in `.example.com`. |
| `CACHE_STORE` | Chooses the cache. It holds the limits on logins and the locks, so all your servers must share it. |

## Files, queues and live updates

| Variable | Does |
|---|---|
| `FILESYSTEM_DISK` | Chooses the disk for uploads and exports. The default is `local`. You may choose another with `files_disk`. |
| `QUEUE_CONNECTION` | Chooses the queue. With `sync`, jobs run inside the request. |
| `BROADCAST_CONNECTION` | Set it to `reverb` for [live updates](../panels/realtime.md). |
| `REVERB_APP_ID`, `REVERB_APP_SECRET` | Identify your application to Reverb. |
| `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Tell the browser where to connect. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Limits the size of a message from the browser. The default is 10,000 bytes. |

By default, the panel doesn't start with a public disk, since anyone with the address can download a file from it. If you accept that, call `allow_public_files_disk`. See [keeping private files private](../production/queues-and-files.md#files).

## Logging in with another service

Each service of a [social login](../users/social-login.md) needs an ID and a secret:

| Service | Variables |
|---|---|
| Google | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` |
| GitHub | `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` |
| Microsoft | `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET` |

Microsoft also reads `MICROSOFT_TENANT`, which limits the login to one organization. The default is `common`, which accepts any account.

## Assistant

The [assistant](../ai-and-api/assistant.md) reads its provider from `AI_PROVIDER`. If you leave it empty, set the provider [in your code](../ai-and-api/assistant.md#setting-the-provider-in-code) instead. Use `provider` for everyone, or `provider_with` to choose one for each user:

| `AI_PROVIDER` | You also need | Default model |
|---|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` | `claude-sonnet-5-5` |
| `openai` | `OPENAI_API_KEY` | `gpt-6.2-sol` |
| `ollama` | `OLLAMA_MODEL` | None |

These variables change a provider's settings:

| Variable | Does |
|---|---|
| `ANTHROPIC_MODEL`, `OPENAI_MODEL` | Choose another model. |
| `ANTHROPIC_BASE_URL`, `OPENAI_BASE_URL` | Send requests to another address, such as a gateway. |
| `OLLAMA_URL` | Gives the address of Ollama. The default is `http://localhost:11434/v1`. |
| `OLLAMA_API_KEY` | Sends a key, if your Ollama server asks for one. |

## AI apps for a whole company

These variables let your company's identity provider [connect AI apps](../ai-and-api/oauth.md#enterprise) for its users:

| Variable | Does |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Names the provider, and turns the feature on. It has to be the same as the `iss` in the provider's tokens. |
| `HALOGEN_MCP_IDP_JWKS_URI` | Gives the HTTPS address of its public keys. You always need it with an issuer. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Lists the signatures you accept, separated by commas. The default is `RS256,ES256`. |
| `HALOGEN_MCP_IDP_TENANT` | Accepts one organization, if the provider serves several. It is compared with the `tenant` in the token. |

## Settings of a plugin

A plugin may read its own settings. This one reads the stock level below which it warns you, from `STOCK_ALERTS_THRESHOLD`:

```rs title="src/admin/plugins/stock_alerts.rs"
use laravel::config::Section;

/// The settings of the shop's Stock alerts plugin.
#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    /// An active product runs low below this many units.
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
```

If you leave the variable out, the level is 10.

Set the plugin's `Config` to this type. Halogen then passes the settings to its `register` and `boot` methods.

The guide on [building a plugin](../plugins/build-a-plugin.md#adding-settings) shows how the plugin uses it.

## Reading the settings in your code

You may read what Laravel understood with `laravel::config()`. These are the parts that matter to a panel:

| Part | Holds |
|---|---|
| `app` | The name, address and environment |
| `session` | How sessions are kept |
| `database` | The database connections |
| `cache` | The cache stores |
| `filesystems` | The disks |
| `queue` | The queue connections |
| `broadcasting` | Live updates |
| `mail` | How emails are sent |
| `social` | The services to log in with |

## Optional features

Some features add code that not every application needs. You may leave them out for a smaller build, or turn on the ones that are off.

Each is a Cargo feature of the `halogen` crate:

| Feature | Default | Adds |
|---|---|---|
| `xlsx` | On | Excel files in [exports](../resources/exporting.md#choosing-the-format) and [imports](../resources/importing.md#reading-excel-workbooks). |
| `generators` | On | The [commands](commands.md) that write files. |
| `passkeys` | On | [Passkeys](../users/multi-factor-authentication.md#offering-passkeys). |
| `phone` | On | The [phone input](../forms/phone-input.md). |
| `search` | Off | Searching a table [through your search engine](../tables/searching.md#engine). |
| `dev-mcp` | Off | The server for [coding agents](../getting-started/ai-coding-agents.md). |
| `testing` | Off | `FakeIdentityProvider` for your tests, and `FakeAuthenticator` if `passkeys` is on too. |

To leave out one that is on, set `default-features = false` and list the others. Put `testing` under your dev-dependencies, since only tests need it.

The crates of the renderers, `halogen-react`, `halogen-vue` and `halogen-svelte`, have one feature, `ssr`, which is off. It adds the script for [drawing pages on the server](../production/performance.md#server-rendering).

You choose the [database driver](databases.md) in your application too.
