---
title: Beside a Laravel PHP Application
description: Add a panel to the Laravel application you already have, and find the names you know from Nova.
---

## Introduction

Halogen runs inside your Laravel application, so there is no second application to connect. The panel uses the models, policies, users and queue you already have. A panel that you add to a running application changes nothing outside its own address.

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
| [Saved views](../tables/tabs-and-saved-views.md#saved-views) | `saved_views` |
| [Discussions and shared drafts](../panels/collaboration.md) | `halogen_discussion_messages`, `halogen_discussion_mutes`, `halogen_collaboration_drafts` |
| [Imports](../resources/importing.md) | `halogen_import_rows`, and Laravel's own `job_batches` |
| [Assistant](../ai-and-api/assistant.md) | `halogen_conversations` and its messages and tokens, `halogen_screens` |
| [Access tokens](../ai-and-api/access-tokens.md) | `halogen_access_tokens` |
| [OAuth](../ai-and-api/oauth.md) | Tables that start with `halogen_oauth_` |

If you already keep notifications in `notifications`, you don't need another migration. The panel's bell shows only the messages that were sent to it.

### Knowing which middleware runs

The panel has a middleware stack of its own, and doesn't use your `web` group. It handles the session, the cookies and the CSRF token in the same way. If your `web` group sets a locale or checks a subscription, that middleware doesn't run in the panel. Pass it to the panel's `middleware` or `authMiddleware` method.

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
