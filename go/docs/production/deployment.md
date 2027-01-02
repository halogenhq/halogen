# Deployment

Build your application, set it up for production and check a release before your team uses it.

## Introduction

Your panel is part of your Laravel application, so one deployment releases both. This page covers what the panel adds to it. For the server itself, read [Laravel's deployment guide](https://laravel.com/go/docs/0.x/deployment).

If you have deployed Laravel before, you may start with the [checklist](#checklist) at the end.

## Building the application

If your application has a frontend, build it first:

```sh
npm ci
npm run build
```

This builds the pages of your application, your [own components](../customization/custom-components.md#building-the-javascript) and your [own stylesheet](../customization/themes.md#compiling-your-own-stylesheet). The commands that create the last two add them to the `build` script of your `package.json`:

```json {title="package.json"}
"build": "vite build && npm run build:halogen && npm run build:halogen-theme"
```

Vite empties `public/build` first, so the panel's builds come after it. If you write the script yourself, keep this order. Don't use a `postbuild` script, which npm skips where an `.npmrc` sets `ignore-scripts`, as Laravel's does.

Then build the release binary:

```sh
go build -o shop .
```

Copy the binary, `shop` here, to the server. Send the files your application reads from the disk with it, such as `public`.

The `-o` option names the binary. These pages call it `shop`, and run its commands as `./shop migrate`.

The panel's scripts and styles are inside the binary. You only need Node on the server for [server rendering](performance.md#server-rendering).

Start the binary in your application's directory, or set `APP_BASE_PATH` to that directory. The application also needs a `storage` directory it can write to.

## Setting the environment

The panel reads Laravel's own settings. Check these before the first release:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
APP_KEY=base64:...

SESSION_DRIVER=database
SESSION_SECURE_COOKIE=true
CACHE_STORE=database
QUEUE_CONNECTION=database
```

- `APP_NAME` is the panel's name, unless you set another with `BrandName`.
- `APP_URL` is the address in your emails and notifications. Use the public one, with `https`. Your company's [identity provider](../ai-and-api/oauth.md#enterprise) uses it too.
- `APP_KEY` must be the same on every server and in every release. To change it, keep the old key in `APP_PREVIOUS_KEYS`.

Set `DATABASE_URL` too, and whatever your [plugins](../plugins/index.md) ask for.

## Trusting your proxy and hosts

If a load balancer stands in front of your application, tell Laravel which networks it uses. Your logs and rate limits then see the visitor's address instead of the load balancer's. List the hosts your application answers in the same place:

```go title="bootstrap/app.go"
import (
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/middleware"

	"shop/bootstrap"
)

// Options returns Shop's application behind its load balancer, which
// answers the store's host and its subdomains.
func Options() laravel.Options {
	options := bootstrap.Options()
	options.Middleware = func(m *laravel.Middleware, _ *config.Config) {
		m.TrustedProxies = []string{"10.0.0.0/8"}
		m.Replace(middleware.TrustHosts{Hosts: []string{"shop.example.com", "*.shop.example.com"}})
	}

	return options
}

```

Replace `10.0.0.0/8` with your load balancer's networks. A request for a host that isn't on the list gets a `400` response. If your [tenants have domains of their own](../users/tenant-domains-and-billing.md), add those too.

### Giving the panel its own domain

By default, the panel answers on every host, at its ID, so a panel named `admin` opens at `/admin`. To give it a host of its own, use the `Domain` method:

```go title="admin/panel.go"
Domain("admin.shop.example.com").
Path("/")
```

With the path `/`, the panel opens at `https://admin.shop.example.com`. The links in its emails use this host too. Two panels may share a domain if their paths differ.

Laravel must trust the domain, or its pages answer `400`. By default, it trusts `APP_URL`'s host and its subdomains. Add any other domain to your list of hosts, as above.

## Sharing sessions between servers

If you run more than one server, keep the sessions and the cache in a store they all reach, such as `database` or `redis`. Set `SESSION_DOMAIN` only when several subdomains share one login.

A session ends after `SESSION_LIFETIME` minutes without use. Opening a page, saving, and searching or filtering a list count as use. Work that only reads doesn't, such as the global search, the options of a select and a page that refreshes itself. When a session ends, the user logs in again, and chooses any unsaved files again. A user who checked "Remember me" at the login is logged back in without the form, so for them `SESSION_LIFETIME` sets no limit. To log out everyone who is idle, with a warning first, give the panel [a limit of its own](../users/login.md#idle-timeout). A panel may also [end every login](../users/login.md#login-lifetime) after a set time.

### Waiting for another request

The panel handles the page visits and saves of one session one at a time, so that two of them can't overwrite each other's changes. By default, a request holds the session for up to 10 seconds, and the next one waits up to 10 seconds. You may change both using `SessionLock` and `SessionLockWait`:

```go title="admin/panel.go"
SessionLock(30 * time.Second).
SessionLockWait(5 * time.Second)
```

If the wait runs out, the user sees a message. The response is `423`, with a `Retry-After` header of one second. A wait of zero answers at once.

A request that takes longer than the lock may still overlap the next one. Keep the lock longer than your slowest save. The shortest is one second.

The lock needs a cache that all your servers share. Sessions kept in a cookie have no lock.

:::warning
You may turn the lock off using `WithoutSessionLock`. Two requests at once can then undo each other, which may lose a message or bring back a session that logged out.
:::

## Using read replicas

If your database has read replicas, the panel reads from them and writes to the primary. A replica may be a moment behind. After a request that writes, the panel therefore reads from the primary for two seconds, in the same session. Whoever saves a record sees what they saved. Everybody else still reads from the replicas.

List your replicas in `DB_READ_HOSTS`, separated by commas:

```ini
DATABASE_URL=postgres://shop:secret@primary.internal/shop
DB_READ_HOSTS=replica-1.internal,replica-2.internal
```

Leave `DB_STICKY` on, which is the default. The request that writes then reads its own changes.

If your replicas may be further behind, add Laravel's middleware to the panel with a longer time:

```go title="admin/panel.go"
Middleware(middleware.PreventStaleDatabaseReads{Window: 10 * time.Second})
```

Three things to know:

- Only your default connection is covered. A resource on another connection may show an older record right after a save.
- The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) have no session. A script that reads right after it writes may get the older record.
- Work that only reads the session doesn't start the two seconds, even if it writes to the database. An upload and a message in a discussion are examples.

If the cache is in the same database, every page visit writes to it, and most reads then go to the primary. Keep the cache in Redis or on a connection of its own.

## Connecting with a read-only user

Some panels only show data, such as the orders of a system that something else writes. You may then connect with a database user that can't write:

```sql
CREATE ROLE shop_panel LOGIN PASSWORD 'secret';
GRANT USAGE ON SCHEMA public TO shop_panel;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO shop_panel;
```

Lists, searches, View pages and exports that download at once only read. The rest of the panel needs three things:

- **Another place for the session, the cache and the jobs.** By default, all three write to the database. For example, use `SESSION_DRIVER=redis`, `CACHE_STORE=redis` and `QUEUE_CONNECTION=redis`.
- **Policies that refuse each write.** Your team then sees no button that would fail. See [Authorize a resource](../users/authorization.md).
- **A right to change three columns of the users.** Laravel changes the row of the person who logs in or out:

  ```sql
  GRANT UPDATE (password, remember_token, updated_at) ON users TO shop_panel;
  ```

Those changes are:

- A logout replaces the remember token.
- A login with **Remember me** creates the token if there is none.
- A login hashes the password again if your app's hashing settings differ from those of the stored hash.

An action that calls a service still works. Use [`WithoutDatabaseTransactions`](../actions/index.md#call-a-service), which reads the record without locking it. A lock needs the right to update the table.

Leave out what keeps its own rows in the database: the [activity log](../resources/activity-log.md), saved views, dashboard layouts, notifications, discussions and exports on the queue. Or grant the right to write their tables.

## Releasing a version

If a release changes the database, pause the panel while you migrate. Then check the release and bring the panel back.

### Pausing the panel

The `halogen:down` command shows a maintenance page on every panel:

```sh
./shop halogen:down --retry=60 --refresh=15 --with-secret
```

The panels answer `503` until you bring them back, while `/up` keeps answering.

You may pass these options:

| Option | Does |
|---|---|
| `--retry` | Set the `Retry-After` header, in seconds. |
| `--refresh` | Reload the maintenance page after this many seconds. |
| `--with-secret` | Print an address that lets you in during maintenance. |
| `--secret` | Choose the secret in that address yourself. |

The secret address lets your browser past the maintenance page for 12 hours. You still log in as usual. Share it only with the people who check the release. A secret takes letters, digits, `-` and `_`.

The command writes to your cache, so the web server and the console must share one. It refuses the `memory` and `discard` stores.

The rest of your application stays up. To pause your own pages too, let your platform show a maintenance page.

### Checking the release

Migrate the database once, and then run the [health checks](health-checks.md):

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

If the checks find nothing, bring the panels back and restart your queue workers:

```sh
./shop halogen:up
./shop queue:restart
```

### What an open tab does

A tab that is open during a release keeps the scripts of the version it loaded:

- When the user opens another page, the browser loads it in full, with the scripts of the release.
- When a part of the page comes from a script that is gone, the panel says that it was updated, with a **Reload page** button. A list or a counter that refreshes itself shows the same message.
- A form with unsaved changes stays on the page. The message asks the user to save first.

If your web server or a CDN serves the panel's scripts, keep the files of the last release beside the next ones for a day. Their names change with their content, so they don't clash, and an open tab still finds its parts.

### Running two versions at once

If you replace your servers one by one, two versions answer behind one address for a while. A page from one version may ask for a script that only the other has. When a server gets a visit from a page of another version, it asks the browser to load the page in full, as in [an open tab](#what-an-open-tab-does). Between two servers, this can happen on several visits in a row.

To avoid this, pause the panel until every server has the same version. If you can't pause it:

- Keep the scripts of the last release within reach. A CDN or a disk that your servers share may keep the files of both releases in `/vendor/halogen-…/assets/`, since a changed file has another name.
- Keep each visitor on one server with your load balancer's sticky sessions, or move all traffic to the updated servers at once.
- Migrate the database first, and only add to it. Remove a column in a later release, once no server reads it.
- Restart the workers last. The queue may still hold a job from the old version, so don't rename what it reads in the same release.

Your load balancer may use `/up` to see that the application runs. To see that the panel can work too, use its [readiness route](health-checks.md#checking-a-server-before-it-gets-traffic), and send visitors to a server only after this route answers `204`.

## Going back

If a release fails in production, you may put the last version back. Its code expects the database as it was, so look at the migrations of the release first:

| The release | Before the last version returns |
|---|---|
| Changed nothing in the database | You have nothing to undo. |
| Added a table, or a column that may be empty | Leave it. The last version doesn't read it. |
| Added a column that needs a value | Undo the migration, because the last version saves without that column. |
| Renamed something, or changed how data is stored | Undo the migration. |
| Dropped a table or a column, or wrote over data | Undo the migration, and take the lost data from the backup. |

Then pause the panel, empty the queue, undo the migrations and start the last version, in this order.

Migrations in Laravel Go only run forward. To undo one, write another migration that puts the database back, add it to the code of the last version and build that version. Copy the build of the last version over the one on the server. A process that runs keeps the code it started with, so stop the web server's processes before you copy, and start them again after the migrations:

```sh
./shop halogen:down --retry=60

# Stop the scheduler and the workers here

./shop queue:work --stop-when-empty

# Stop the web server's processes and copy the build of the last version here

./shop migrate --force
./shop halogen:doctor --strict

# Start the web server's processes here

./shop halogen:up

# Start the workers and the scheduler here
```

`migrate:status` lists the migrations of the failed release as `ran, not registered`. Laravel doesn't run them again, so give a migration another name if it has to run in your next try.

`queue:work --stop-when-empty` runs the jobs that wait, with the code that queued them. The last version may not understand a job from the release. Two things to know:

- Pass it the connection and the queues that your workers listen to.
- It doesn't wait for a job with a delay, or for one that runs again later. If the last version can't run such a job, wait until it has run, or delete what is left with `queue:clear`.

Stop a worker with the signal that your process manager sends, so that it finishes its job first. `queue:restart` isn't enough here, because the process manager starts the worker again.

Keep the same `APP_KEY`, or the panel can't read its encrypted columns.

Restore the whole backup only if nothing else brings the data back. You lose everything that your users saved after it was made. To get back one dropped column, restore the backup to another database and copy the column from there.

## Using a CDN

A CDN may keep the panel's own files. It must never keep a page, because a page holds what one user may see. Let the CDN follow the `Cache-Control` header, and never keep a response that has none:

| Address | A CDN may keep it |
|---|---|
| `/vendor/halogen-…`, in `assets/` or with a version in the address | For a year. The address changes with the file. |
| `/vendor/halogen-…`, any other file | Only if it asks the server each time |
| `/admin/lang/…`, the panel's words | For a year with a version in the address |
| Every other address of the panel, with its API and MCP server | Never |

Halogen sets this header on its files.

Don't add a rule such as "cache everything" for the panel's address. One address answers with a page or with JSON, depending on the request's headers. A CDN that ignores them can show JSON to a visitor, or one user's records to another.

- Turn off anything that rewrites HTML or scripts. It breaks the [content security policy](security.md#csp). Cloudflare's Rocket Loader leaves the panel's scripts alone. If you add a script of your own, write `data-cfasync="false"` before its `src`.
- [Trust the CDN's networks](#trusting-your-proxy-and-hosts) as well as your load balancer's. Otherwise your rate limits see many visitors as one.

## Creating the first administrator

A fresh production database has no users, so nobody can log in. After the first migration, create your own account on the server:

```sh
./shop make:halogen-user --name "Olivia Martin" --email olivia@example.com --role admin --verified
```

The command asks for the password, so your shell's history doesn't keep it. Pass whatever your panel's [access rule](../users/index.md) reads, which is the role here. If your users have an `is_admin` column instead, pass `--is-admin`.

If no panel would let the user in, the command creates nothing and tells you. This usually means that you still have the rule the installer wrote, which lets nobody in outside local work. [Write your own](../getting-started/installation.md#choosing-who-may-open-the-panel), release it, and run the command again.

You may then [invite the rest of your team](../users/inviting-colleagues.md) from the panel, or let them [register](../users/registration.md).

## Deploying to Laravel Cloud

On Laravel Cloud, turn on the scheduler. Keep files in buckets, since a server's own disk doesn't last.

For the queue, use a managed queue through the `cloud` connection, or run a worker.

## Backing up

A backup of your panel has three parts:

- **The database**, which holds your records and the tables of the panel.
- **The disks with uploads**, both the public one and the [private one](queues-and-files.md#files). Exports and imports are on the private disk too. You may leave them out, because the panel deletes them after a week.
- **`APP_KEY`**, with the keys in `APP_PREVIOUS_KEYS`. Without it you can't read encrypted columns, such as the assistant's conversations. Keep it somewhere other than the backup, so that nobody gets both at once.

Take the database and the disks at the same time, since a record names its files. Regularly restore a backup to a test server, open the panel there and look at a record with a file. Somebody should also hear when a backup fails. The [Backup plugin](https://halogenhq.dev/plugins/backup) shows your backups in the panel.

A backup also keeps the [personal data](personal-data.md#what-stays-outside-the-panel) of people you have removed since.

## Production checklist

Before your team uses the panel, check that:

- The application runs with `APP_ENV=production` and `APP_DEBUG=false`, over HTTPS with `SESSION_SECURE_COOKIE=true`.
- `npm run build` [builds your own components and stylesheet too](#building-the-application), in each release.
- You have [created the first administrator](#creating-the-first-administrator) and can log in.
- Your own rule decides [who may enter the panel](../users/index.md), instead of the one the installer wrote for local work.
- Your [tests](../testing/index.md) open every page as each role, and one tenant can't reach another's records.
- A [queue worker and the scheduler](queues-and-files.md) are running, and the worker restarts with each release.
- The [private disk](queues-and-files.md#files) isn't public, and all your servers share it.
- [Live updates](../panels/realtime.md) reach the browser, if you use them, through `BROADCAST_CONNECTION` and the `REVERB_*` settings.
- The [content security policy](security.md#csp) allows every address your panel loads images or scripts from.

- `halogen:doctor --strict` succeeds.
- You have [restored a backup](#backing-up) once, and an [error tracker](health-checks.md#error-tracker) tells somebody about errors.

## Available methods

These methods go on the panel:

| Option | Method | Does |
|---|---|---|
| Domain | `Domain` | Answer on one host. |
| Address | `Path` | Change where the panel opens on its host. |
| Longest hold | `SessionLock` | Set how long a request may hold its session. |
| Longest wait | `SessionLockWait` | Set how long the next request waits. |
| No lock | `WithoutSessionLock` | Let requests of one session overlap. |
