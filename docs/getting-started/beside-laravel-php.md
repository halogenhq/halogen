---
title: Beside a Laravel PHP Application
description: Run a panel on the database of your Laravel PHP application, and find the names you know from Nova.
---

## Introduction

You don't have to move your PHP application to use Halogen. The panel can be a small Laravel :rust[Rust]:go[Go] application of its own that works on the same database. Your customers keep using the PHP application, and your team opens the panel.

The two applications share your records and your users' passwords. They can't share sessions, the cache, the queue or any PHP code. Read [what doesn't work](#limits) before you start.

## Connecting to the same database

Create an application with :rust[`laravel new panel`]:go[`laravel new panel --go`] and [install Halogen](installation.md) in it, but don't run its migrations yet. Then point it at the database of your PHP application, and name the tables that the panel keeps for itself:

```ini {title=".env"}
APP_NAME="Shop Panel"
APP_URL=https://admin.shop.example.com
DATABASE_URL=postgres://shop@localhost/shop

SESSION_TABLE=panel_sessions
DB_CACHE_TABLE=panel_cache
DB_CACHE_LOCK_TABLE=panel_cache_locks
DB_QUEUE_TABLE=panel_jobs
DB_QUEUE_FAILED_TABLE=panel_failed_jobs
```

The panel can't use the tables that are there. Laravel PHP stores the times in them as numbers and the panel stores dates, so neither application can read the other's rows.

The tables for :rust[[job batches](https://laravel.com/rust/docs/0.x/queues#job-batches)]:go[[job batches](https://laravel.com/go/docs/0.x/queues#job-batches)] have no variable in `.env`. Name them in :rust[a config section, in a file that `src/config/mod.rs` lists as `mod queue;`]:go[`Configure`]:

:::rust
::include[../../rust/examples/shop/docs/getting-started/tests/samples/beside_laravel_php.rs#getting-started/beside-laravel-php/batches]{meta='title="src/config/queue.rs"'}
:::

:::go
::include[../../go/examples/shop/docs/getting-started/beside-laravel-php/bootstrap/app.go#getting-started/beside-laravel-php/batches]{meta='title="bootstrap/app.go"'}
:::

If both applications use Redis, give the panel another `REDIS_DB`. The panel doesn't add a prefix to the names of its queues, so a worker could pick up a job that it can't read.

:::warning
Never run `migrate:fresh` in either application. It deletes every table in the database, including those of the other one. Use a separate database for your tests, and run the PHP migrations on it first.
:::

## Deciding who changes the tables

Let one application own each table. The PHP application keeps the tables it has, and the panel only adds tables that nobody else uses. When a page of the panel needs another column on a shared table, write that migration in PHP. Deploy it before the version of the panel that uses it.

Both applications note the migrations they have run in one table, called `migrations`. Each looks for its own names there and ignores the rest. If both have a migration with the same name, the second application believes that it ran already and skips it without a message.

Before you run `migrate` in the panel, change the migrations that it came with:

1. Delete the one that creates the `users` table. That table belongs to the PHP application.
2. Give the ones for the sessions, the cache and the jobs a name that PHP doesn't have, such as `2026_12_22_000001_create_panel_cache_table`. :rust[The name is the name of the file]:go[Change the name in the list in `database/migrations/migrations.go`].
3. :rust[In those files, replace the macro, such as `laravel::cache::tables!()`, with the [migration it stands for](https://laravel.com/rust/docs/0.x/cache), and use the names of your tables in it. The macro always creates the default names.]:go[Leave the functions as they are. They read the names of their tables from your configuration.]

Then run `migrate`, and check the result with `migrate:status`. It lists the migrations of the PHP application as `ran, not registered`, which is fine. If `migrate` stops because a table already exists, a table still has the name of one in PHP.

After that, `php artisan migrate:rollback` may answer `Migration not found`. The last batch is then one of the panel's. Pass the batch you mean, as in `php artisan migrate:rollback --batch=12`.

### Avoiding names that packages use

Some features of Halogen add a table with a name that your PHP application may have:

| Table | In PHP | In Halogen |
|---|---|---|
| `notifications` | Laravel's database notifications | The panel's [notifications](../panels/notifications.md) |
| `activity_log` | The Spatie activity log | The [activity log](../resources/activity-log.md) |

If you have one of them, change the name in the migration that Halogen generates and in the :rust[`#[model(table = "...")]` attribute of the model beside it]:go[call that adds the feature, such as `activitylog.New`].

## Writing the models

The panel doesn't read your Eloquent models. Write one in :rust[Rust]:go[Go] for each table you want to show, with a field for each column you need. Then [generate its resource](../reference/commands.md#makehalogen-resource) and run `halogen:doctor`. It reports a field whose column is missing.

### Reading dates and times

PHP's `timestamps` method creates columns that may be empty. Declare them as :rust[`Option<Timestamp>`]:go[`*time.Time`], in your user model too. If a row has no `created_at` and the field can't be empty, the query fails and the page answers `500`.

The panel reads and writes times in UTC, which is also the default in PHP. If you changed `timezone` in `config/app.php`, the panel shows the wrong hours.

### Keeping soft deletes

A model with PHP's `SoftDeletes` trait has a `deleted_at` column. The panel doesn't use that column until you ask for it. Add [soft deletes](../resources/deleting-records.md) to each of these resources, and both applications see the same trash.

:::warning
Without this step, the panel's list shows the records that PHP deleted, and its **Delete** button removes a record for good.
:::

### Reading JSON columns

If a JSON column maps to a struct, give the struct every key that PHP writes. When a user edits the column in the panel, Halogen writes the whole value, and a key that the struct doesn't have is lost.

PHP writes an empty array as `[]`, even where you expect an object. The panel can't read `[]` into a struct or a map, and the page answers `500`. In PHP, assign `(object) []` so that it writes `{}`, and correct the rows you have.

### Reading enums

:::rust
If you write a column as an enum, give it every value that PHP stores. A row with another value, or with an empty text, can't be read, and the page answers `500`. [Find those rows first](../resources/enums.md#unknown-values).
:::

:::go
Give the type a constant for every value that PHP stores. Any other value shows as it's stored, without a label or a color, so [find those rows first](../resources/enums.md#unknown-values).
:::

### Reading encrypted columns

PHP's `encrypted` cast and :rust[Laravel Rust's `Encrypted` type]:go[`crypt.Encrypted`] use the same format, in both directions. This also works for `encrypted:array`. Both applications need the same `APP_KEY` and the same cipher. If you have no such columns, give the panel a key of its own.

- A value that PHP wrote with the `encrypt` helper isn't readable text. The helper serializes it first, so `tok` arrives as `s:3:"tok";`. Use the cast or `Crypt::encryptString` in PHP.
- If the panel can't decrypt one row, the whole query fails. Leave a column out of the model if you don't need it.

### Matching polymorphic names

In a polymorphic relationship, PHP stores the class of the model, such as `App\Models\Product`. The panel stores a short name, such as `product`. You may choose either:

- To keep what is stored, set the PHP name on the panel's model using :rust[`#[model(morph = "App\\Models\\Product")]`]:go[its `MorphName` method].
- To use short names, call `Relation::enforceMorphMap` in PHP and update the rows you have.

Until the names match, PHP fails with `Class "product" not found` on a row that the panel wrote.

## Signing in

Your users log in to the panel with the email address and the password they already have. PHP hashes passwords with bcrypt by default, and Laravel :rust[Rust]:go[Go] reads and writes the same hashes. A password that changes in one application works in the other.

Keep `BCRYPT_ROUNDS` the same in both. Otherwise each application writes the hash again when the user logs in. The panel ends a session whose hash has changed, so your users would have to log in again and again.

The rule of your panel decides [who may open it](../users/index.md). A column of your PHP application, such as `is_admin`, is a good start.

### Changing argon passwords to bcrypt

The panel can't check a hash from `argon` or `argon2id`. It answers as if the password were wrong. If your PHP application uses one of them, change it to bcrypt first:

```ini {title="PHP: .env"}
HASH_DRIVER=bcrypt
HASH_VERIFY=false
```

With `HASH_VERIFY=false`, PHP still accepts the old hashes, and it writes a bcrypt hash at the user's next login there. After that, the user can log in to the panel. Without it, PHP throws an error for everyone who has an argon hash. A user who doesn't visit the PHP application may [reset their password](../users/password-reset.md) in the panel instead.

### Logging in twice

Each application encrypts and stores its sessions in its own way, so your users log in once to each. If you use a [social login](../users/social-login.md), let both applications use the same provider. The second login then takes one click.

Both applications read the user's `remember_token`. A logout changes it, so the other application forgets "Remember me" and asks for the password once its session ends.

A [second factor](../users/multi-factor-authentication.md) that a user set up in PHP, such as with Fortify, doesn't protect the panel. Halogen has columns of its own for this. Ask your team to set it up in the panel too.

### Giving the panel its own host

Put the panel on a [host of its own](../production/deployment.md#giving-the-panel-its-own-domain), such as `admin.shop.example.com`, and don't set `SESSION_DOMAIN` in either application. On one host, both write a cookie called `XSRF-TOKEN`. If your PHP application uses Laravel 12 or earlier and sends that cookie back, as Inertia and Axios do, its forms fail with a `419` after a visit to the panel.

## Working at the same time

By default, the panel refuses a save if the record's `updated_at` changed after the user opened it. This also catches a save from PHP. PHP stores whole seconds, so two saves within one second look the same. For records that both applications change often, use a [lock version](../resources/editing-records.md), and increase it in PHP as well.

## Finding what you know from Nova [#nova]

If your PHP application has Nova, both can run on the same tables while you move one resource at a time. Most ideas have a counterpart:

| In Nova | In Halogen |
|---|---|
| The `viewNova` gate | The rule you pass to :rust[`Panel::new`]:go[`halogen.NewPanel`] |
| `nova:user` | `make:halogen-user` |
| `nova:resource` | `make:halogen-resource` |
| `$title`, `$search` | :rust[`record_title_attribute`, `globally_searchable_attributes`]:go[`RecordTitleAttribute`, `GloballySearchableAttributes`] |
| `$group` | :rust[`navigation_group`]:go[`NavigationGroup`] |
| `fields` | Three lists: [`form`](../forms/index.md), [`table`](../tables/index.md) and [`infolist`](../infolists/index.md) |
| `fieldsForIndex`, `hideFromIndex`, `onlyOnForms` | Leave the column, the entry or the field out of its list |
| `hideWhenUpdating` | :rust[`hidden_on(Operation::Edit)`]:go[`HiddenOn(schema.OperationEdit)`] |
| `rules`, `creationRules` | Methods of the field, such as :rust[`required` and `max_length`]:go[`Required` and `MaxLength`]. See [validation](../forms/validation.md). |
| `dependsOn` | :rust[`visible_when`]:go[`VisibleWhen`] and the other [conditions](../forms/conditional-fields.md), or :rust[`after_state_updated`]:go[`AfterStateUpdated`] |
| `canSee`, `canSeeWhen` | :rust[`visible_for`]:go[`VisibleFor`], with an ability |
| `sortable`, `help`, `placeholder` | :rust[`sortable`, `helper_text`, `placeholder`]:go[`Sortable`, `HelperText`, `Placeholder`] |
| `displayUsing` | :rust[`TextColumn::computed`]:go[`table.NewComputedTextColumn`] |
| `Text`, `Number`, `Password`, `Slug` | [`TextInput`](../forms/text-input.md) |
| `Boolean`, `BooleanGroup` | `Toggle` or `Checkbox`, and `CheckboxList` |
| `Trix`, `Markdown`, `Code` | `RichEditor`, `MarkdownEditor`, `CodeEditor` |
| `Badge`, `Status` | A text column with :rust[`badge`]:go[`Badge`] |
| `Stack` | :rust[`Stack`]:go[`NewStack`] in the [layout of a table](../tables/layout.md) |
| `BelongsTo` | A [select of a relationship](../forms/relationship-select.md) |
| `HasMany`, `BelongsToMany` | A [relation manager](../resources/managing-relationships.md) |
| `indexQuery` | :rust[`query`]:go[`Scope`, or `QueryFunc` if the query needs the user] |
| Filters, `nova:filter` | [Filters](../tables/filters.md) of the table |
| Lenses, `nova:lens` | [Lenses](../resources/lenses.md) |
| Actions, `nova:action` | [Actions](../actions/index.md), with `make:halogen-action` |
| `DestructiveAction` | An action with the danger color that :rust[`requires_confirmation`]:go[`RequiresConfirmation`] |
| `ShouldQueue` on an action | A [queued action](../actions/queued-actions.md) |
| The `Actionable` trait | The [activity log](../resources/activity-log.md) |
| Value, Trend and Partition metrics | [Stats](../widgets/stats.md) and [charts](../widgets/charts.md) |
| Dashboards | [Dashboards](../widgets/dashboards.md) |
| Impersonation | [Impersonation](../users/impersonation.md) |
| Traffic Cop | A [lock version](../resources/editing-records.md) |
| Tools, cards and custom fields | [Custom pages](../panels/custom-pages.md) and [custom components](../customization/custom-components.md) |

Two habits change:

- **Policies.** Nova lets a policy leave methods out. In Halogen, a [policy](../users/policies.md) answers for each thing the resource can do.
- **Actions.** Nova runs an action on a collection, even for one record. In Halogen, an action works on one record, and a [bulk action](../actions/bulk-actions.md) on a selection.

## What doesn't work [#limits]

- **Shared sessions.** A login in one application isn't a login in the other.
- **Shared queues and cache.** The panel can't dispatch a PHP job, run one or clear a PHP cache key.
- **Model events.** An observer or a listener in PHP doesn't hear about a save in the panel. If a save has to do more than write the row, do it in a [hook](../resources/lifecycle-hooks.md) or call your PHP application over HTTP.
- **Policies, scopes, accessors and validation rules.** The panel knows only what you write in it. If PHP hides rows with a global scope, such as those of another tenant, add the same condition to the resource's :rust[`query`]:go[`Scope`].
- **Argon hashes and serialized values.** The panel reads neither.

## Checking the setup

Before your team uses the panel, try these with a copy of your database:

- Log in with an account that was created in PHP. Change its password in the panel, then log in to PHP.
- Save a record in the panel and open it in PHP. Compare the times and the JSON columns.
- Delete a record in the panel and look for it in PHP's trash.
- Run `migrate:status` in both applications. Neither should have a pending migration.
