# Configuration

Look up the environment variables a panel reads, and the features you may turn on or leave out.

## Introduction

This page lists the environment variables of a panel. Use them for what differs between your computer and your server, such as a password. Everything else, such as pages and colors, goes in the [panel's methods](panel-methods.md).

Laravel reads most of these variables, and the panel uses the result. A plugin may [read variables of its own](#settings-of-a-plugin).

You may keep them in the `.env` file on your computer. After a change, restart your web server and your queue workers.

## Application

| Variable | Does |
|---|---|
| `APP_NAME` | Names your application. The panel shows it unless you set `BrandName`. |
| `APP_ENV` | Says where the application runs. Use `production` on your server. A few tools for developers only work with `local` or `testing`. |
| `APP_DEBUG` | Shows the details of an error. Use `false` in production. |
| `APP_KEY` | Encrypts cookies and secrets. Every server needs the same key. |
| `APP_PREVIOUS_KEYS` | Lists older keys, separated by commas, so that you can change `APP_KEY`. |
| `APP_URL` | Gives your public address. Emails and passkeys use it. |
| `APP_BASE_PATH` | Gives your application's directory, if your server starts it from another one. |
| `DATABASE_URL` | Connects to [your database](databases.md). |

`MAIL_LOGO_URL` is the address of the [logo in your emails](../panels/appearance.md#setting-the-logo-of-emails). Without it, they show `APP_NAME`.

To [draw pages on the server](../production/performance.md#server-rendering), set `INERTIA_SSR` to `true`. The panel also needs `SSR`, and the script from `halogen:ssr` has to run.

`APP_URL` doesn't limit where the panel answers. To give the panel an address of its own, use the `Domain` method.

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
| `FILESYSTEM_DISK` | Chooses the disk for uploads and exports. The default is `local`. You may choose another with `FilesDisk`. |
| `QUEUE_CONNECTION` | Chooses the queue. With `sync`, jobs run inside the request. |
| `BROADCAST_CONNECTION` | Set it to `reverb` for [live updates](../panels/realtime.md). |
| `REVERB_APP_ID`, `REVERB_APP_SECRET` | Identify your application to Reverb. |
| `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Tell the browser where to connect. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Limits the size of a message from the browser. The default is 10,000 bytes. |

By default, the panel doesn't start with a public disk, since anyone with the address can download a file from it. If you accept that, call `AllowPublicFilesDisk`. See [keeping private files private](../production/queues-and-files.md#files).

## Logging in with another service

Each service of a [social login](../users/social-login.md) needs an ID and a secret:

| Service | Variables |
|---|---|
| Google | `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET` |
| GitHub | `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` |
| Microsoft | `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET` |

Microsoft also reads `MICROSOFT_TENANT`, which limits the login to one organization. The default is `common`, which accepts any account.

## Assistant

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

```go title="admin/plugins/stock_alerts.go"
import (
	"fmt"

	laravel "go.laravel.com"
)

// Settings are what the deployment decides of the plugin.
type Settings struct {
	// Threshold is the number of units that an active product has fewer of
	// in stock when it runs low.
	Threshold int
}

// Install reads the threshold from STOCK_ALERTS_THRESHOLD, 10 units unless
// the deployment sets it.
func (*StockAlerts) Install(app *laravel.Registrar) error {
	threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10)
	if threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}
	app.Services(&Settings{Threshold: threshold})

	return nil
}

```

If you leave the variable out, the level is 10.

Your application calls `Install` once, when it starts. The plugin reads the settings later with `laravel.ServicesOf[*Settings](ctx)`.

The guide on [building a plugin](../plugins/build-a-plugin.md#adding-settings) shows how the plugin uses it.

## Reading the settings in your code

You may read what Laravel understood with `config.From(ctx)`. These are the parts that matter to a panel:

| Part | Holds |
|---|---|
| `App` | The name, address and environment |
| `Session` | How sessions are kept |
| `Database` | The database connections |
| `Cache` | The cache stores |
| `Filesystems` | The disks |
| `Queue` | The queue connections |
| `Broadcasting`, `Reverb` | Live updates |
| `Mail` | How emails are sent |
| `Social` | The services to log in with |

## Optional features

Some features add code that not every application needs. You may leave them out for a smaller build, or turn on the ones that are off.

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

You choose the [database driver](databases.md) in your application too.
