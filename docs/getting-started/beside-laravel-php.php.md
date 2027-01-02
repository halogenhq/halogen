---
title: Beside a Laravel PHP Application
description: Add a panel to the Laravel application you already have, beside its packages, and find the names you know from Nova.
---

## Introduction

Halogen runs inside your Laravel application, so there is no second application to connect. The panel uses the models, policies, users and queue you already have. It answers under its own address and leaves the pages of your site as they are.

This page is for an application that is already in use. If you start from an empty one, read [Installation](installation.md) instead.

## Adding the panel

[Install Halogen](installation.md) in your application. If something else already answers at `/admin`, give the panel another name. The name also becomes its address:

```sh
php artisan halogen:install office --renderer={renderer}
```

This panel opens at `/office`. The panel's `path` and `domain` methods move it somewhere else.

### Checking what the panel adds to your database

The installer adds no table by itself. Some features need one, and you add its migration when you turn the feature on:

| Feature | Tables |
|---|---|
| [Notifications](../panels/notifications.md) | `notifications`, which is Laravel's own table |
| [Activity log](../resources/activity-log.md) | `halogen_activity_log` |
| [Saved views](../tables/tabs-and-saved-views.md#saved-views) | `halogen_saved_views` |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | `halogen_dashboard_layouts` |
| [Discussions and shared drafts](../panels/collaboration.md) | `halogen_discussion_messages`, `halogen_discussion_mutes`, `halogen_collaboration_drafts` |
| [Imports](../resources/importing.md) | `halogen_import_rows`, and Laravel's own `job_batches` |
| [Assistant](../ai-and-api/assistant.md) | `halogen_conversations` and its messages and tokens, `halogen_screens` |
| [Access tokens](../ai-and-api/access-tokens.md) | `halogen_access_tokens` |
| [OAuth](../ai-and-api/oauth.md) | Tables that start with `halogen_oauth_` |

If you already keep notifications in `notifications`, you don't need another migration. The panel's bell shows only the messages that were sent to it.

### Knowing which middleware runs

The panel has a middleware stack of its own, and doesn't use your `web` group. It handles the session, the cookies and the CSRF token in the same way. If your `web` group sets a locale or checks a subscription, that middleware doesn't run in the panel. Pass it to the panel's `middleware` or `authMiddleware` method.

Neither runs for the links of uploaded files, the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). Middleware that they need too, such as one that picks a database, goes in your application's global middleware.

## Using your models

A resource works on an Eloquent model, so the panel follows what the model says:

- **Relations.** Halogen finds a relation by the return type of its method, such as `BelongsTo`. Add it where your model has none.
- **Casts.** A field reads and writes the value through your cast. An enum gives a select its options. If a row holds a value that the enum has no case for, the list answers `500`, so [find those rows first](../resources/enums.md#unknown-values).
- **Encrypted columns.** The panel shows the decrypted value and saves it encrypted. The database can't search or sort such a column.
- **Soft deletes.** If the model uses the `SoftDeletes` trait, **Delete** moves the record to the trash. [Add the filter and the actions](../resources/deleting-records.md) to show the trash in the panel.
- **Global scopes.** A record that a global scope hides stays hidden in the panel. If your site hides drafts this way and your team should see them, [lift the scope](../users/authorization.md#reachable-records) in the resource's `query` method.
- **Events.** An observer hears about a save in the panel, as it does about any other save.
- **Polymorphic names.** The panel stores what your morph map says, or the name of the class without one.

Halogen sets the fields of your form on the model one by one, so `$fillable` doesn't limit a form. The form itself does: a request can't change a column that the form doesn't have.

### Writing the policies

The panel asks your policy before each thing it does. A method that the policy doesn't have refuses. For example, without `viewAny` the resource isn't in the menu. The panel's test names the methods that are missing, and [Policies](../users/policies.md) lists them all.

Remember that your site uses the same policy. When you allow something for the panel's sake, you allow it there too.

## Signing in

Your users sign in with the email address and the password they already have. The panel uses Laravel's own hashing, so it works with every hash that your application reads.

The panel shares the session of your site. A user who is logged in on your site is also logged in to the panel, and a logout in one ends both. This holds as long as both use the same guard. If your team has a guard of its own, name it with the panel's `guard` method [before you migrate](../users/index.md#users-in-a-table-of-their-own).

Being logged in isn't enough to open the panel. Its rule decides [who may](../users/index.md). A column that you have, such as `is_admin`, is a good start.

### Keeping a starter kit's pages

An application from one of [Laravel's starter kits](https://laravel.com/docs/starter-kits) already has pages to log in, to register and to change a profile. They keep working, and the panel adds its own login page under its own address. Your customers use the pages of the site, and your team those of the panel.

If a user turned on two-factor authentication in the starter kit, the panel asks for the same code. It uses the challenge page of Laravel Fortify, as [Multi-Factor Authentication](../users/multi-factor-authentication.md) explains.

The panel has no registration page unless you add one with its `registration` method.

### Using another login package

Some packages add a login or a check of their own:

- **LDAP.** The panel's form looks for the user in your `users` table, by email address and password. To ask a directory, use [your application's login page](../users/login.md#using-your-applications-login-page).
- **A second factor.** The panel's form asks for the panel's factors and for Fortify's. If another package asks for the code, use your application's login page too.
- **WorkOS.** Pass its `ValidateSessionWithWorkOS` middleware to the panel's `authMiddleware`, as the starter kit does on its own routes.

## Using it beside other packages [#packages]

Most packages need no setup for the panel. These do.

### Jetstream

Jetstream keeps a hash of the user's password in the session, and logs the user out when it no longer matches. A user who changes their password in the panel then has to log in again on your site. To keep them logged in, listen for Halogen's [`PasswordChanged`](../reference/events.md) event, and call `session()->forget('password_hash_sanctum')` in the listener.

### Ziggy

Ziggy's `@routes` prints the address of every named route in your pages, and a resource has more than sixty. To leave the panel's out, add `halogen.*` to `except` in `config/ziggy.php`.

### Security headers

The panel sends a [Content Security Policy](../production/security.md) of its own, with a nonce for its scripts. If bepsvpt/secure-headers sends one too, add its middleware to your `web` group and not to the global middleware. The panel then keeps its own.

Spatie's laravel-csp leaves a response that has a policy alone, so it needs no change.

### Impersonation

To work as another user in the panel, use the panel's own [impersonation](../users/impersonation.md). The panel logs out a user whom lab404/laravel-impersonate switched, because the password in the session is another user's.

### Auditing

owen-it/laravel-auditing looks for the user in the guards that `config/audit.php` lists. If the panel has a guard of its own, add it to `user.guards` there.

### Spatie's permissions

[Spatie's roles and permissions](../users/authorization.md#roles-and-permissions) work in your policies. With teams, they need one more line.

### An MCP server of your own

If your application has an MCP server with OAuth beside the panel's, [register its OAuth routes after the panel's](../ai-and-api/mcp-server.md).

### Debugbar and Telescope

Both work with the panel. While `APP_DEBUG` is on, the panel doesn't compress its answers, so that they can read them.

### Laravel Vapor

Publish the panel's files in the `build` steps of `vapor.yml`, after `composer install`. Vapor then serves them from its CDN:

```yaml {title="vapor.yml"}
build:
    - 'composer install --no-dev'
    - 'php artisan vendor:publish --tag=halogen-assets --force'
```

An upload goes through your application, and Lambda takes a request of up to 6 MB. The file is a third larger on its way there, so keep `maxSize` at 4 MB or less.

## A database for each tenant [#tenant-databases]

Halogen's own [tenants](../users/tenancy.md) share one database. If a package gives each customer a database, the panel can follow it.

### Opening the panel on a tenant's domain

This setup is for stancl/tenancy, with a domain for each tenant. Follow the package's own guide first. Then connect the panel:

1. Write a middleware that picks the tenant. On a host that `config('tenancy.central_domains')` lists, it returns `$next($request)`. On any other, it returns what the `handle` method of the package's `InitializeTenancyByDomain` returns.
2. Add it to the global middleware using `$middleware->append()` in `bootstrap/app.php`. The panel's pages, its files and the API then read the same database.
3. Pass the package's `PreventAccessFromCentralDomains` and `ScopeSessions` to the panel's `middleware` method. The first keeps the panel off your central domains, and the second ties a session to its tenant.

Then check the rest of your setup:

- **Assets.** Set `asset_helper_tenancy` to `false` in `config/tenancy.php`. The panel's scripts and styles are the same for every tenant, and aren't in a tenant's storage.
- **Migrations.** Move those of Halogen, `users`, `sessions` and `notifications` to `database/migrations/tenant`, and run `php artisan tenants:migrate`.
- **Users.** Give them UUID keys. Halogen runs one import of a user at a time, and knows the user by their key. With numbers, user 1 of one tenant can't start an import while user 1 of another has one running.
- **Queue and cache.** Keep the queue outside the tenants' databases, and use a cache store with tags, such as Redis. Exports, imports, queued actions and emails then run for the tenant that started them.

Run Halogen's commands for every tenant with `tenants:run`, as in `php artisan tenants:run halogen:prune`.

The [MCP server](../ai-and-api/mcp-server.md) and [OAuth](../ai-and-api/oauth.md) answer on one host only, that of `APP_URL`, so they can't serve each tenant on its own domain.

### Keeping the panel outside the tenants

With spatie/laravel-multitenancy, your own team may use a panel that belongs to no tenant. The package expects a tenant in every queued job, so list Halogen's jobs in `config/multitenancy.php`:

```text {title="config/multitenancy.php"}
'not_tenant_aware_jobs' => [
    Halogen\Accounts\EmailAuthenticationCode::class,
    Halogen\Accounts\EmailChangeLink::class,
    Halogen\Accounts\EmailChangeNotice::class,
    Halogen\Accounts\ResetPasswordLink::class,
    Halogen\Accounts\VerifyEmailLink::class,
    Halogen\Discussions\AnswerQuestion::class,
    Halogen\Discussions\DeliverMessage::class,
    Halogen\Discussions\SendDiscussionEmail::class,
    Halogen\Events\DiscussionChanged::class,
    Halogen\Events\NotificationBroadcast::class,
    Halogen\Events\RecordsChanged::class,
    Halogen\Broadcasting\NavigationChanged::class,
    Halogen\Export\FinishExport::class,
    Halogen\Export\PlanExport::class,
    Halogen\Export\WriteExportPart::class,
    Halogen\Imports\FinishImport::class,
    Halogen\Imports\WriteImportChunk::class,
    Halogen\Notifications\StoredNotification::class,
    Halogen\Runs\FinishAction::class,
    Halogen\Runs\RunAction::class,
],
```

The [Webhooks plugin](https://halogenhq.dev/plugins/webhooks) adds `Halogen\Webhooks\SendEvent`.

## Working at the same time

Your site, your jobs and the panel may all change the same record. By default, the panel compares the fields of the form and `updated_at` with what the user opened. If they differ, it doesn't overwrite the other save without asking. For records that change often, use a [lock version](../resources/editing-records.md#stale-saves).

## Finding what you know from Nova [#nova]

If you know Laravel Nova, most ideas have a counterpart:

| In Nova | In Halogen |
|---|---|
| The `viewNova` gate | The gate you pass to the panel's `accessFor` |
| `nova:user` | `make:halogen-user` |
| `nova:resource` | `make:halogen-resource` |
| `$title`, `$search` | `recordTitle`, `globalSearch` |
| `$group` | `navigationGroup` |
| `fields` | Three lists: [`form`](../forms/index.md), [`table`](../tables/index.md) and [`infolist`](../infolists/index.md) |
| `fieldsForIndex`, `hideFromIndex`, `onlyOnForms` | Leave the column, the entry or the field out of its list |
| `hideWhenUpdating` | `hiddenOn(Operation::Edit)` |
| `rules`, `creationRules` | Methods of the field, such as `required` and `maxLength`. See [validation](../forms/validation.md). |
| `dependsOn` | `visibleWhen` and the other [conditions](../forms/conditional-fields.md), or `afterStateUpdated` |
| `canSee`, `canSeeWhen` | `visibleFor`, with an ability |
| `sortable`, `help`, `placeholder` | `sortable`, `helperText`, `placeholder` |
| `displayUsing` | `TextColumn::computed` |
| `Text`, `Number`, `Password`, `Slug` | [`TextInput`](../forms/text-input.md) |
| `Boolean`, `BooleanGroup` | `Toggle` or `Checkbox`, and `CheckboxList` |
| `Trix`, `Markdown`, `Code` | `RichEditor`, `MarkdownEditor`, `CodeEditor` |
| `Badge`, `Status` | A text column with `badge` |
| `Stack` | `Stack` in the [layout of a table](../tables/layout.md) |
| `BelongsTo` | A [select of a relationship](../forms/relationship-select.md) |
| `HasMany`, `BelongsToMany` | A [relation manager](../resources/managing-relationships.md) |
| `indexQuery` | `query` |
| Filters, `nova:filter` | [Filters](../tables/filters.md) of the table |
| Lenses, `nova:lens` | [Lenses](../resources/lenses.md) |
| Actions, `nova:action` | [Actions](../actions/index.md), with `make:halogen-action` |
| `DestructiveAction` | An action with the danger color and `requiresConfirmation` |
| `ShouldQueue` on an action | A [queued action](../actions/queued-actions.md) |
| The `Actionable` trait | The [activity log](../resources/activity-log.md) |
| Value, Trend and Partition metrics | [Stats](../widgets/stats.md) and [charts](../widgets/charts.md) |
| Dashboards | [Dashboards](../widgets/dashboards.md) |
| Impersonation | [Impersonation](../users/impersonation.md) |
| Traffic Cop | [Stale saves](../resources/editing-records.md#stale-saves), which are on by default |
| Tools, cards and custom fields | [Custom pages](../panels/custom-pages.md) and [custom components](../customization/custom-components.md) |

Two habits change:

- **Policies.** Nova lets a policy leave methods out. In Halogen, a [policy](../users/policies.md) answers for each thing the resource can do.
- **Actions.** Nova runs an action on a collection, even for one record. In Halogen, an action works on one record, and a [bulk action](../actions/bulk-actions.md) on a selection.

## Checking the setup

Before your team uses the panel, try these with a copy of your database:

- Run the test that the installer wrote. It names each problem it finds in the panel.
- Run `php artisan halogen:doctor`. It compares your resources with your database.
- Sign in as someone who mustn't open the panel, and check that it answers `403`.
- Save a record in the panel, and check what your observers and listeners did.
- Start a queue worker, and run an [export](../resources/exporting.md).
