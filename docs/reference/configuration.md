---
title: Configuration
description: Look up the environment variables a panel reads, and the features you may turn on or leave out.
type: reference
related:
  - reference/panel-methods
  - reference/databases
  - production/deployment
  - production/security
  - ai-and-api/assistant
---

## Introduction

This page lists the environment variables of a panel. Use them for what differs between your computer and your server, such as a password. Everything else, such as pages and colors, goes in the [panel's methods](panel-methods.md).

Laravel reads :rust[most of these variables]:go[most of these variables]:php[these variables in the files of `config`], and the panel uses the result. A plugin may [read variables of its own](#settings-of-a-plugin).

You may keep them in the `.env` file on your computer. After a change, :rust[restart your web server and your queue workers.]:go[restart your web server and your queue workers.]:php[restart your queue workers, and Octane if you use it. In production, run `php artisan optimize` again too, since the application reads its [cache](../production/performance.md#caching-the-panels-files).]

## Application

| Variable | Does |
|---|---|
| `APP_NAME` | Names your application. The panel shows it unless you set :rust[`brand_name`]:go[`BrandName`]:php[`brandName`]. |
| `APP_ENV` | Says where the application runs. Use `production` on your server. A few tools for developers only work with `local` or `testing`. |
| `APP_DEBUG` | Shows the details of an error. Use `false` in production. |
| `APP_KEY` | Encrypts cookies and secrets. Every server needs the same key. |
| `APP_PREVIOUS_KEYS` | Lists older keys, separated by commas, so that you can change `APP_KEY`. |
| `APP_URL` | Gives your public address. Emails and passkeys use it. |
| `APP_BASE_PATH` | Gives your application's directory, if your server starts it from another one. |
| :rust[`DATABASE_URL`]:go[`DATABASE_URL`]:php[`DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME`, `DB_PASSWORD`] | Connects to [your database](databases.md). |

:::rust
`MAIL_LOGO_URL` is the address of the [logo in your emails](../panels/appearance.md#setting-the-logo-of-emails). Without it, they show `APP_NAME`.
:::

:::go
`MAIL_LOGO_URL` is the address of the [logo in your emails](../panels/appearance.md#setting-the-logo-of-emails). Without it, they show `APP_NAME`.
:::

:rust[To [draw pages on the server](../production/performance.md#server-rendering), set `INERTIA_SSR` to `true`. The panel also needs `ssr`, and the script from `halogen:ssr` has to run.]:go[To [draw pages on the server](../production/performance.md#server-rendering), set `INERTIA_SSR` to `true`. The panel also needs `SSR`, and the script from `halogen:ssr` has to run.]:php[If a panel [draws pages on the server](../production/performance.md#server-rendering), `INERTIA_SSR_ENABLED=false` turns that off, and `INERTIA_SSR_URL` says where Node answers.]

`APP_URL` doesn't limit where the panel answers. To give the panel an address of its own, use the :rust[`domain`]:go[`Domain`]:php[`domain`] method.

:::rust
Exports to Excel write a temporary file. If the usual directory is full or read-only, choose another with `TMPDIR`.
:::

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
| `FILESYSTEM_DISK` | Chooses the disk for uploads and exports. The default is `local`. You may choose another with :rust[`files_disk`]:go[`FilesDisk`]:php[`filesDisk`]. |
| `QUEUE_CONNECTION` | Chooses the queue. With `sync`, jobs run inside the request. |
| `BROADCAST_CONNECTION` | Set it to `reverb` for [live updates](../panels/realtime.md). |
| `REVERB_APP_ID`, `REVERB_APP_SECRET` | Identify your application to Reverb. |
| `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Tell the browser where to connect. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Limits the size of a message from the browser. The default is 10,000 bytes. |

By default, the panel doesn't start with a public disk, since anyone with the address can download a file from it. If you accept that, call :rust[`allow_public_files_disk`]:go[`AllowPublicFilesDisk`]:php[`allowPublicFilesDisk`]. See [keeping private files private](../production/queues-and-files.md#files).

## Logging in with another service

:::rust
Each service of a [social login](../users/social-login.md) needs an ID and a secret:

| Service | Variables |
|---|---|
| Google | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` |
| GitHub | `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` |
| Microsoft | `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET` |

Microsoft also reads `MICROSOFT_TENANT`, which limits the login to one organization. The default is `common`, which accepts any account.
:::

:::go
Each service of a [social login](../users/social-login.md) needs an ID and a secret:

| Service | Variables |
|---|---|
| Google | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` |
| GitHub | `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` |
| Microsoft | `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET` |

Microsoft also reads `MICROSOFT_TENANT`, which limits the login to one organization. The default is `common`, which accepts any account.
:::

:::php
Each service of a [social login](../users/social-login.md) needs an entry in `config/services.php`, such as `github`:

| Key | Holds |
|---|---|
| `client_id` | The ID that the service gave you. |
| `client_secret` | The secret that goes with it. |
| `redirect` | `null`. The panel builds the address itself. |
:::

## Assistant

::::rust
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
::::

::::go
The [assistant](../ai-and-api/assistant.md) reads its provider from `AI_PROVIDER`. If you leave it empty, set the provider [in your code](../ai-and-api/assistant.md#setting-the-provider-in-code) instead. Use `Provider` for everyone, or `ProviderFunc` to choose one for each user:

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
::::

::::php
The [assistant](../ai-and-api/assistant.md) uses a provider of `config/ai.php`, from Laravel's AI SDK. You name it [in your code](../ai-and-api/assistant.md#providers) with `provider`, or with `providerUsing` to choose one for each user. These variables set the providers up:

| Variable | Does |
|---|---|
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` | Give the key of the provider. |
| `ANTHROPIC_URL`, `OPENAI_URL` | Send requests to another address, such as a gateway. |
| `OPENAI_COMPATIBLE_URL`, `OPENAI_COMPATIBLE_API_KEY` | Give the address and the key of the `openai-compatible` provider. Name its model in your code. |
::::

## AI apps for a whole company

::::rust
These variables let your company's identity provider [connect AI apps](../ai-and-api/oauth.md#enterprise) for its users:

| Variable | Does |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Names the provider, and turns the feature on. It has to be the same as the `iss` in the provider's tokens. |
| `HALOGEN_MCP_IDP_JWKS_URI` | Gives the HTTPS address of its public keys. You always need it with an issuer. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Lists the signatures you accept, separated by commas. The default is `RS256,ES256`. |
| `HALOGEN_MCP_IDP_TENANT` | Accepts one organization, if the provider serves several. It is compared with the `tenant` in the token. |
::::

::::go
These variables let your company's identity provider [connect AI apps](../ai-and-api/oauth.md#enterprise) for its users:

| Variable | Does |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | Names the provider, and turns the feature on. It has to be the same as the `iss` in the provider's tokens. |
| `HALOGEN_MCP_IDP_JWKS_URI` | Gives the HTTPS address of its public keys. You always need it with an issuer. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | Lists the signatures you accept, separated by commas. The default is `RS256,ES256`. |
| `HALOGEN_MCP_IDP_TENANT` | Accepts one organization, if the provider serves several. It is compared with the `tenant` in the token. |
::::

::::php
There are no variables for this. You name your company's identity provider in your code, with the `identityProvider` method, to [connect AI apps](../ai-and-api/oauth.md#enterprise) for its users.
::::

## Settings of a plugin

A plugin may read its own settings. This one reads the stock level below which it warns you, from `STOCK_ALERTS_THRESHOLD`:

::include[../../rust/examples/shop/docs/reference/src/configuration.rs#reference/configuration/1]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/settings/stock_alerts.go#reference/configuration/1]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/config/stock-alerts.php#reference/configuration/1]{meta='title="config/stock-alerts.php"'}

If you leave the variable out, the level is 10.

:::rust
Set the plugin's `Config` to this type. Halogen then passes the settings to its `register` and `boot` methods.
:::

:::go
Your application calls `Install` once, when it starts. The plugin reads the settings later with `laravel.ServicesOf[*Settings](ctx)`.
:::

:::php
The plugin reads the level with `config()->integer('stock-alerts.threshold')`. A plugin that is a package has this file too, and its service provider adds it to your configuration.
:::

The guide on [building a plugin](../plugins/build-a-plugin.md#adding-settings) shows how the plugin uses it.

## Reading the settings in your code

You may read what Laravel understood with :rust[`laravel::config()`]:go[`config.From(ctx)`]:php[`config()`, as in `config('app.name')`. In your code, never call `env()` outside the files of `config`, because it returns `null` once the configuration is cached]. These are the parts that matter to a panel:

| Part | Holds |
|---|---|
| :rust[`app`]:go[`App`]:php[`app`] | The name, address and environment |
| :rust[`session`]:go[`Session`]:php[`session`] | How sessions are kept |
| :rust[`database`]:go[`Database`]:php[`database`] | The database connections |
| :rust[`cache`]:go[`Cache`]:php[`cache`] | The cache stores |
| :rust[`filesystems`]:go[`Filesystems`]:php[`filesystems`] | The disks |
| :rust[`queue`]:go[`Queue`]:php[`queue`] | The queue connections |
| :rust[`broadcasting`]:go[`Broadcasting`, `Reverb`]:php[`broadcasting`, `reverb`] | Live updates |
| :rust[`mail`]:go[`Mail`]:php[`mail`] | How emails are sent |
| :rust[`social`]:go[`Social`]:php[`services`] | The services to log in with |

## Optional features

Some features add code that not every application needs. :rust[You may leave them out for a smaller build, or turn on the ones that are off.]:go[You may leave them out for a smaller build, or turn on the ones that are off.]:php[You turn these on by adding a package to your application:]

:::rust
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
:::

:::go
You turn most of them on by importing a package:

| Feature | How to turn it on |
|---|---|
| Commands | List `console.New[models.User]()` in `Packages`, in your `laravel.Options`. |
| Excel exports | Pass `xlsx.Workbook{}` from `export/xlsx` to [`Formats`](../resources/exporting.md#choosing-the-format). An export writes CSV by default, and `Formats` replaces that. To offer both, write `Formats(export.CSV{}, xlsx.Workbook{})`. |
| Excel imports | Pass `xlsx.Reader{}` from `imports/xlsx` to the panel's [`WorkbookImports`](../resources/importing.md#reading-excel-workbooks). An import reads the first sheet. |
| Server rendering | Pass `ssr.Module()` from the `ssr` package of your renderer, such as `react/ssr`, to the panel's [`SSR`](../production/performance.md#server-rendering). |
| A search engine | List your model in `Searchable`, in your `laravel.Options`. See [using a search engine](../tables/searching.md#engine). |
| Coding agents | Build with the `halogen_dev_mcp` tag. See [AI coding agents](../getting-started/ai-coding-agents.md). |

If you import neither `xlsx` package, your binary doesn't contain the Excel library. To see what it contains, run `go list -deps .`.

The `halogentest` package checks each response in your tests without any setup. It also has `NewFakeAuthenticator`, which stands in for a passkey, and `NewFakeIdentityProvider`, which stands in for your company's login.
:::

:::php
| Feature | Package |
|---|---|
| Excel files in [exports](../resources/exporting.md#choosing-the-format) and [imports](../resources/importing.md#reading-excel-workbooks) | `openspout/openspout`, 5.16.1 or later |
| [Phone inputs](../forms/phone-input.md) | `giggsey/libphonenumber-for-php-lite` |
| [Live updates](../panels/realtime.md) | `laravel/reverb` |
| An application that [stays in memory](../production/performance.md#caching-the-panels-files) | `laravel/octane` |
| Files in an S3 bucket | `league/flysystem-aws-s3-v3` |
:::

You choose the [database driver](databases.md) in your application too.
