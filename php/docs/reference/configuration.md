# Configuration

Look up the environment variables a panel reads, and the features you may turn on or leave out.

## Introduction

This page lists the environment variables of a panel. Use them for what differs between your computer and your server, such as a password. Everything else, such as pages and colors, goes in the [panel's methods](panel-methods.md).

Laravel reads these variables in the files of `config`, and the panel uses the result. A plugin may [read variables of its own](#settings-of-a-plugin).

You may keep them in the `.env` file on your computer. After a change, restart your queue workers, and Octane if you use it. In production, run `php artisan optimize` again too, since the application reads its [cache](../production/performance.md#caching-the-panels-files).

## Application

| Variable | Does |
|---|---|
| `APP_NAME` | Names your application. The panel shows it unless you set `brandName`. |
| `APP_ENV` | Says where the application runs. Use `production` on your server. A few tools for developers only work with `local` or `testing`. |
| `APP_DEBUG` | Shows the details of an error. Use `false` in production. |
| `APP_KEY` | Encrypts cookies and secrets. Every server needs the same key. |
| `APP_PREVIOUS_KEYS` | Lists older keys, separated by commas, so that you can change `APP_KEY`. |
| `APP_URL` | Gives your public address. Emails and passkeys use it. |
| `APP_BASE_PATH` | Gives your application's directory, if your server starts it from another one. |
| `DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME`, `DB_PASSWORD` | Connects to [your database](databases.md). |

If a panel [draws pages on the server](../production/performance.md#server-rendering), `INERTIA_SSR_ENABLED=false` turns that off, and `INERTIA_SSR_URL` says where Node answers.

`APP_URL` doesn't limit where the panel answers. To give the panel an address of its own, use the `domain` method.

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
| `FILESYSTEM_DISK` | Chooses the disk for uploads and exports. The default is `local`. You may choose another with `filesDisk`. |
| `QUEUE_CONNECTION` | Chooses the queue. With `sync`, jobs run inside the request. |
| `BROADCAST_CONNECTION` | Set it to `reverb` for [live updates](../panels/realtime.md). |
| `REVERB_APP_ID`, `REVERB_APP_SECRET` | Identify your application to Reverb. |
| `REVERB_APP_KEY`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` | Tell the browser where to connect. |
| `REVERB_APP_MAX_MESSAGE_SIZE` | Limits the size of a message from the browser. The default is 10,000 bytes. |

By default, the panel doesn't start with a public disk, since anyone with the address can download a file from it. If you accept that, call `allowPublicFilesDisk`. See [keeping private files private](../production/queues-and-files.md#files).

## Logging in with another service

Each service of a [social login](../users/social-login.md) needs an entry in `config/services.php`, such as `github`:

| Key | Holds |
|---|---|
| `client_id` | The ID that the service gave you. |
| `client_secret` | The secret that goes with it. |
| `redirect` | `null`. The panel builds the address itself. |

## Assistant

The [assistant](../ai-and-api/assistant.md) uses a provider of `config/ai.php`, from Laravel's AI SDK. You name it [in your code](../ai-and-api/assistant.md#providers) with `provider`, or with `providerUsing` to choose one for each user. These variables set the providers up:

| Variable | Does |
|---|---|
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` | Give the key of the provider. |
| `ANTHROPIC_URL`, `OPENAI_URL` | Send requests to another address, such as a gateway. |
| `OPENAI_COMPATIBLE_URL`, `OPENAI_COMPATIBLE_API_KEY` | Give the address and the key of the `openai-compatible` provider. Name its model in your code. |

## AI apps for a whole company

There are no variables for this. You name your company's identity provider in your code, with the `identityProvider` method, to [connect AI apps](../ai-and-api/oauth.md#enterprise) for its users.

## Settings of a plugin

A plugin may read its own settings. This one reads the stock level below which it warns you, from `STOCK_ALERTS_THRESHOLD`:

```php title="config/stock-alerts.php"
return [
    // An active product with fewer units runs low.
    'threshold' => (int) env('STOCK_ALERTS_THRESHOLD', 10),
];
```

If you leave the variable out, the level is 10.

The plugin reads the level with `config()->integer('stock-alerts.threshold')`. A plugin that is a package has this file too, and its service provider adds it to your configuration.

The guide on [building a plugin](../plugins/build-a-plugin.md#adding-settings) shows how the plugin uses it.

## Reading the settings in your code

You may read what Laravel understood with `config()`, as in `config('app.name')`. In your code, never call `env()` outside the files of `config`, because it returns `null` once the configuration is cached. These are the parts that matter to a panel:

| Part | Holds |
|---|---|
| `app` | The name, address and environment |
| `session` | How sessions are kept |
| `database` | The database connections |
| `cache` | The cache stores |
| `filesystems` | The disks |
| `queue` | The queue connections |
| `broadcasting`, `reverb` | Live updates |
| `mail` | How emails are sent |
| `services` | The services to log in with |

## Optional features

Some features add code that not every application needs. You turn these on by adding a package to your application:

| Feature | Package |
|---|---|
| Excel files in [exports](../resources/exporting.md#choosing-the-format) and [imports](../resources/importing.md#reading-excel-workbooks) | `openspout/openspout`, 5.20.2 or later |
| [Phone inputs](../forms/phone-input.md) | `giggsey/libphonenumber-for-php-lite` |
| [Live updates](../panels/realtime.md) | `laravel/reverb` |
| An application that [stays in memory](../production/performance.md#caching-the-panels-files) | `laravel/octane` |
| Files in an S3 bucket | `league/flysystem-aws-s3-v3` |

You choose the [database driver](databases.md) in your application too.
