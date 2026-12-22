---
title: Beside a Laravel PHP Application
description: Run a panel on the database of your Laravel PHP application, and find the names you know from Nova.
type: how-to
related:
  - getting-started/installation
  - getting-started/coming-from-filament
  - users/login
  - production/deployment
  - reference/databases
---

## Introduction

You don't have to move your PHP application to use Halogen. The panel can be a small :rust[Laravel Rust]:go[Laravel Go] application of its own that works on the same database. Your customers keep using the PHP application, and your team opens the panel.

The two share your data and the passwords of your users. They don't share sessions, the cache or the queue. This page sets that up.

## Connecting to the same database

Create an application with :rust[`laravel new panel`]:go[`laravel new panel --go`] and [install Halogen](installation.md) in it. Then point it at the database of your PHP application, and keep its sessions, cache and queue apart:

```ini {title=".env"}
APP_NAME="Shop Panel"
APP_URL=https://admin.shop.example.com
DATABASE_URL=postgres://shop@localhost/shop

SESSION_TABLE=panel_sessions
DB_CACHE_TABLE=panel_cache
DB_CACHE_LOCK_TABLE=panel_cache_locks
QUEUE_CONNECTION=redis
REDIS_DB=2
```

Laravel PHP has tables called `sessions` and `cache` too, but it stores the times in them as numbers, and the panel stores dates. Neither application can use the tables of the other.

The same is true of `jobs`, `failed_jobs` and `job_batches`. Redis is the easiest home for the panel's queue. Give it a `REDIS_DB` that your PHP application doesn't use. Its failed jobs and batches still go to the database, so change those names in the panel's queue configuration, under :rust[`failed` and `batches`]:go[`Failed` and `Batches`].

Give the panel its own `APP_KEY`, unless it has to read columns that PHP encrypts. For those, copy the key.

:::warning
Never run `migrate:fresh` in either application. It deletes every table in the database, including those of the other one. Use a separate database for your tests.
:::

## Deciding who changes the tables

Let one application own each table. The easiest rule is that the PHP application keeps the tables it has, and the panel only adds tables that nobody else uses.

Both applications note the migrations they have run in a table called `migrations`. This works, because each one only looks for its own names. A name that both have is the exception. The second application believes that it ran already, and skips it. New applications start with such names, for example `0001_01_01_000000_create_users_table`. In the panel:

1. Delete the migration of the `users` table. It belongs to the PHP application.
2. Rename the ones for the cache, the sessions and the jobs, such as to `2026_12_22_000001_create_panel_cache_table`.
3. :rust[In those files, replace the macro, such as `laravel::cache::tables!()`, with the [migration it stands for](https://laravel.com/rust/docs/0.x/cache), and change the names of its tables to yours.]:go[Leave what they do as it is. They take the names of their tables from your configuration.]
4. Run `migrate`, and check with `migrate:status`. It also lists the migrations of the PHP application, as `ran, not registered`.

When a page of the panel needs a new column on a shared table, write that migration in PHP. Deploy it before the version of the panel that uses it.

## Writing the models

The panel doesn't read your Eloquent models. Write one in :rust[Rust]:go[Go] for each table you want to show, with a field for each column you need. Then [generate its resource](../reference/commands.md#makehalogen-resource), and run `halogen:doctor`. It reports a field whose column is missing.

Look out for these differences:

- **Times.** The panel reads and writes them in UTC. This is also the default in PHP. If you changed `timezone` in `config/app.php`, the hours in the panel are wrong.
- **Polymorphic relationships.** PHP stores the class of a model, as in `App\Models\Product`. The panel looks for the name `product`. Set the stored name on your model using :rust[`#[model(morph = "App\\Models\\Product")]`]:go[its `MorphName` method].
- **Encrypted columns.** PHP's `encrypted` cast and :rust[Laravel Rust's `Encrypted` type]:go[`crypt.Encrypted`] use the same format, if both applications have the same `APP_KEY` and cipher.
- **Model events.** An observer or a listener in PHP doesn't hear about a save in the panel. Neither does a PHP cache. If a save has to do more than write the row, do it in a [hook](../resources/lifecycle-hooks.md) or ask your PHP application over HTTP.

## Signing in

Your users log in to the panel with the email address and the password they already have. PHP hashes passwords with bcrypt by default, and :rust[Laravel Rust]:go[Laravel Go] reads and writes the same hashes. A password that changes on one side works on the other.

- Keep `BCRYPT_ROUNDS` the same in both. Otherwise each application writes the hash again at a login, and the panel then ends the user's other sessions.
- A hash from `argon` or `argon2id` doesn't work in the panel. Those users need to [reset their password](../users/password-reset.md) first.

A login isn't shared, because each application encrypts and stores its sessions in its own way. Users therefore log in once to each. If you use single sign-on or a [social login](../users/social-login.md), let both applications use the same provider, so that the second login takes one click.

Give the panel a [host of its own](../production/deployment.md#giving-the-panel-its-own-domain), such as `admin.shop.example.com`. On one host, both applications would write a cookie called `XSRF-TOKEN`, and a form in one of them fails with a `419` after a visit to the other. For the same reason, don't set `SESSION_DOMAIN` in either.

Both applications also read the user's `remember_token`. A logout changes it, so the other one forgets "Remember me" and asks for the password once its session ends.

The rule of your panel decides [who may open it](../users/index.md). A column of your PHP application, such as `is_admin`, is a good start.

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
| `indexQuery` | :rust[`query`]:go[`QueryFunc`] |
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

## Checking the setup

Before your team uses the panel, try these with a copy of your database:

- Log in with an account that was created in PHP, then change its password in the panel and log in to PHP.
- Save a record in the panel and open it in PHP. Compare the times.
- Run `migrate:status` in both applications. Neither should have a pending migration that belongs to the other.
