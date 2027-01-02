# Health Checks

Check your panels against the database, tell a load balancer when a server is ready and see what happens in production.

## Introduction

Your panel can start while its database misses a column or an index. The `halogen:doctor` command compares your panels with the database and tells you what to fix:

```sh
php artisan halogen:doctor
```

It also checks your production settings. To test the panel's private disk, it writes a small file there and deletes it again.

The command looks at the panel alone. For checks of your whole application on a page of the panel, such as free disk space, use the [Health plugin](https://halogenhq.dev/plugins/health).

## Running the checks in a release

Run the command after you migrate, with the settings of your production server. Add `--strict`, so that the release stops when there is something to fix:

```sh
php artisan migrate --force
php artisan optimize
php artisan halogen:doctor --strict
```

You may pass these options:

| Option | Does |
|---|---|
| `--strict` | Fail when there is a finding. [Your own choices](#your-own-choices) and the advice on [large tables](#large-tables) and [translations](#texts-without-a-translation) don't count. |
| `--json` | Print the report as JSON. |
| `--advisories` | Also [look for known security problems](#advisories). |

### Checking for known security problems

The `--advisories` option looks for known security problems in the version of Halogen that you run. It downloads Halogen's [published advisories](https://github.com/halogenhq/halogen/security/advisories) from GitHub. For each one that names your version, it says how severe it is and which release fixes it.

If the command can't download them, it fails. If your production server has no internet access, run it in your continuous integration instead:

```yaml {title=".github/workflows/security.yml"}
- run: php artisan halogen:doctor --advisories --strict
  env:
    GITHUB_TOKEN: ${{ github.token }}
```

Why the token? Without one, GitHub answers 60 requests an hour for each IP address, and the command fails once they are used up. The machines of a continuous integration share their addresses, so others may have used them. The token needs no permission.

The command can't check Halogen if Composer installed it from a branch or a directory. For your [plugins](../plugins/index.md) and other packages, run `composer audit` as well.

## Fixing what it finds

### Tables and columns

A missing table or column usually means that a migration didn't run, or ran on another connection.

The command also reports a field that may be left empty while its column refuses `null`. Make the field required or the column nullable.

### Text lengths

The command reports a text field without a limit whose column has one. If the column holds 255 characters, give the field the same [limit](../forms/validation.md#limiting-the-length), so that the form refuses a longer text.

### Indexes

A [unique](../forms/validation.md) field needs a unique index, because two people may save the same value at once. Add one on its column alone. In a list that belongs to a tenant, a unique index on the tenant's column and the field's together is fine too.

### Large tables

When a table reaches 100,000 rows, the command prints advice for its list under "As products grows", with the name of the list:

- **The related records.** A column that holds the key of a related record needs an index. If that record can be of several types, index the type and the key together.
- **The sorting.** Each column that your team can sort or reorder by needs an index. If the list belongs to a tenant or a parent record, put the owner's column first. A [translated](../forms/translatable-fields.md) column needs none, since none would help its order.
- **The order.** The list's default order needs an index on all of its columns. The command prints the exact one, which ends with the record's key. It starts with the tenant's or the parent's column, if the list has one.
- **The search.** A search for a part of a word reads every row. Choose a `searchMode` that reads an index.
- **The count.** Each page counts the rows of the list. Limit the count with `countLimit`, or skip it with `simplePaginate` or `cursorPaginate`.

You may add the indexes in a migration:

```php title="database/migrations/2026_12_10_019000_index_the_order_lookups.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->index('user_id');
        });
        Schema::table('categories', function (Blueprint $table): void {
            $table->index('position');
        });
    }
};
```

A table grows on any day, so this is advice only: `--strict` still succeeds. The page on [large tables](performance.md#large-tables) shows each fix, and how to add an index [while people work](performance.md#adding-an-index-while-people-work).

### Settings

Some settings are fine while you develop but not in production. The command reports these:

- `APP_DEBUG` is on, so an error can show details of your application to anyone. Set it to `false`.
- The cache store is `array` or `null`, which keeps nothing. Failed logins aren't counted, and a queued action says that it didn't run, even when it did. Set `CACHE_STORE` to a store that your servers share, such as `database`.
- The mailer is `log` or `array`, so nobody gets the panel's emails, such as a link to reset a password. The command only reports this if your panel sends emails.
- The panel serves [AI apps](../ai-and-api/mcp-server.md) or [OAuth](../ai-and-api/oauth.md), and `APP_URL` has no `https`. Apps connect at that address alone.
- The queue uses `sync`, or the session is kept in a cookie. [Choose others](deployment.md#setting-the-environment).
- The application has no cache of its configuration, events, routes or panels, so each request builds them again. Run `php artisan optimize` [in each release](deployment.md#building-the-application).
- The scripts in `public/vendor` belong to another release. Run `php artisan vendor:publish --tag=halogen-assets --force`.
- The files for [server rendering](performance.md#server-rendering) belong to an older release. Run `php artisan halogen:ssr` and restart Node.
- A language of the panel has no messages, so the panel is in English. [Add the translations](../panels/languages.md#translations).
- A translation of one of Halogen's messages lost a placeholder, such as `:count`, so your team doesn't see the value. [Write it back](../panels/languages.md#translations).
- An import can't read [Excel workbooks](../resources/importing.md#reading-excel-workbooks), because the installed OpenSpout is too old. It still reads CSV files.

If your application has a `phpstan.neon`, the command also says on your own machine, where `APP_ENV` is `local`, what PHPStan lacks to find a wrong column in your resources: [Larastan](../getting-started/installation.md), level 5 or higher, Halogen's extension or `parseModelCastsMethod`. This is advice only: `--strict` still succeeds.

### Your own choices

Some methods turn off a protection because your code says so. The command reports each one that you call, so that your team doesn't forget it. Since you chose it, `--strict` still succeeds:

- `withoutHistoryEncryption`: the browser's history isn't encrypted. Read about [the history](security.md#protecting-the-browsers-history).
- `allowPublicFilesDisk`: the disk of your private files may be public. Read about [private files](queues-and-files.md#files).

### Tables of a feature

Some features need tables of their own, such as [notifications](../panels/notifications.md), the [activity log](../resources/activity-log.md), [dashboard layouts](../widgets/dashboards.md#layouts), [editing together](../panels/collaboration.md), [access tokens](../ai-and-api/access-tokens.md), [OAuth](../ai-and-api/oauth.md) and [imports](queues-and-files.md#preparing-for-imports). If you turned one on without its migration, the command names the missing table.

### Texts without a translation

If the panel speaks more than one language, the command lists the texts that a language leaves in English, such as a label you added last week. Add them to that language's [file](../panels/languages.md#translating-your-own-texts), such as `lang/vi.json`. This is advice only: `--strict` still succeeds.

### Colors that are hard to read

If you changed the look of the panel, the command measures its [colors](../customization/design-tokens.md#checking-the-contrast) and lists each pair that is hard to read. This is advice only: `--strict` still succeeds.

## Reading the report as JSON

If a script reads the result, ask for JSON:

```sh
php artisan halogen:doctor --json --strict
```

The report has `problems` and `panels` at the top. On your own machine, `analysis` lists what [PHPStan](#settings) lacks, if anything, which `problems` doesn't count. Everything else is inside a panel:

| Path | Holds |
|---|---|
| `problems` | The number of findings and advisories, without [your own choices](#your-own-choices). |
| `advisories[]` | The known problems of your version of Halogen, with `--advisories`. It is missing when that version is unknown, since nothing was checked. |
| `panels[].id`, `panels[].findings` | The name of a panel, and what is wrong with it. |
| `panels[].resources[]` | The `slug` and the `findings` of each resource. Its `policy` pairs each `ability` with the `method` that answers it. |
| `panels[].resources[].growth[]` | The advice for a resource whose table is large. It is missing when there is none. |
| `panels[].plugins[]` | The `id`, `name`, `version`, `schema` and `assetModules` of each plugin. |
| `panels[].themes`, `panels[].iconSets` | The themes and icon sets the panel uses. |
| `panels[].contrast[]` | Each pair of colors that is hard to read. It is missing when there is none. |
| `panels[].untranslated[]` | The `locale` and the `words` that it leaves in English. |

A plugin's `version` is `null` when it isn't known, as for one inside your own application.

Each of the `advisories` has the `id`, `severity`, `summary`, `url` and `fixed` version of a known problem. The `fixed` version is `null` when no version fixes the problem. The `severity` is `low`, `medium`, `high` or `critical`.

Each asset module has its `module` and its `renderer`. The renderer is `null` for custom elements, which work with any.

## Checking a server before it gets traffic

Laravel answers `/up` as soon as the application runs. If your load balancer should also wait for the database and the disk, add a readiness route using the `readinessRoute` method:

```php title="app/Providers/AdminPanelProvider.php"
->readinessRoute();
```

`GET /admin/ready` checks this panel alone, and answers with one of these statuses:

| Status | When |
|---|---|
| `204` | The panel can work. |
| `503` | The database doesn't answer, a table or a column that the panel reads is missing, or the disk can't be written to. |

It also answers `503` during [maintenance](deployment.md#pausing-the-panel). Other findings, such as a missing index, don't change the status. A slow list therefore never takes your servers out of the load balancer.

The route needs no login, and its answer doesn't say what is wrong. Run the command to see that.

Your load balancer may ask as often as it likes. The checks read the structure of your tables, never their rows, and write a small file. Each server runs them at most once every ten seconds, and answers with the last result in between. After you fix a problem, the route may therefore need ten seconds to notice. Maintenance is checked on every request.

Each server keeps the result in Laravel's `file` cache store, whichever store your application uses. The route still works when the cache that your servers share is down.

## Tracing requests

[Telescope](https://laravel.com/docs/telescope), [Pulse](https://laravel.com/docs/pulse) and [Nightwatch](https://nightwatch.laravel.com) show what each request did, with its queries, gate checks, cache and jobs. They work with the panel without any setup of its own.

Each route has a name, so you can tell the pages apart. The list of products is `halogen.admin.products.index`, and its edit page is `halogen.admin.products.edit`. To see all of them, run `php artisan route:list --name=halogen`.

## Sending errors to a tracker

When something fails on the server, the user sees a short message, and Laravel writes the error to your log. Halogen reports the errors of the panel, its queued work and the assistant through Laravel too, so an error tracker that you set up for your application gets them all.

For Sentry, install its [package for Laravel](https://docs.sentry.io/platforms/php/guides/laravel/). For another service, pass a closure to `report` in `bootstrap/app.php`, as Laravel's guide on [errors](https://laravel.com/docs/13.x/errors#reporting-exceptions) shows.

A refused request or a wrong value in a form isn't an error, so the tracker doesn't get it. Errors in the browser, such as one in a component of your own, need the [tracker's script in the page](../customization/custom-components.md#when-a-component-fails).

## Watching for security events

The panel sends an [event](../reference/events.md) for each of these:

| Event | Sent when |
|---|---|
| `Failed` | Somebody gives a wrong password, or may not enter the panel. |
| `Lockout` | Too many attempts stopped a login. |
| `Login`, `Logout` | A user logs in or out. |
| `LoggedOutForInactivity` | The panel [logged out an idle user](../users/login.md#idle-timeout). |
| `LoginExpired` | The panel ended [a login that lasted too long](../users/login.md#login-lifetime). |
| `PasswordResetLinkSent`, `PasswordReset` | Somebody asks for a reset link, or uses it. The first is sent only if an account has the address. |
| `SecondFactorFailed` | Somebody knows a password but gives a wrong code or passkey. |
| `PasswordConfirmationFailed` | A user gives a wrong password where a page asks for it again. |
| `AuthorizationDenied` | A user tries something they may not do. |
| `ExportDownloaded` | A user downloads an export. |
| `ImportStarted`, `ImportEnded` | An import starts, or ends with its count of written and refused rows. |
| `AiToolCalled` | An AI app or the assistant calls a [tool](../ai-and-api/mcp-server.md#following-what-apps-do). |

The events of the first four rows are Laravel's own, in `Illuminate\Auth\Events`. The others are in `Halogen\Events`.

You may listen for one as you do for any Laravel event. This listener reports each lockout:

```php title="app/Listeners/ReportLockout.php"
use Illuminate\Auth\Events\Lockout;
use Illuminate\Support\Facades\Log;

final class ReportLockout
{
    public function handle(Lockout $event): void
    {
        Log::warning('Review login activity.', ['path' => $event->request->path(), 'ip' => $event->request->ip()]);
    }
}
```

Laravel finds the listener in `app/Listeners` by the event that its `handle` method takes.

These events hold logins, addresses and names of records. Decide who may read them, and how long you keep them. You may also [test that an event is sent](../testing/actions-and-accounts.md#events-and-notifications).

## Available methods

This method goes on the panel:

| Option | Method | Does |
|---|---|---|
| Readiness | `readinessRoute` | Tell a load balancer when a server is ready. |
