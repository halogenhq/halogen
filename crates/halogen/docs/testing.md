# Testing

- [Introduction](#introduction)
- [Setting up](#setting-up)
- [Multi-factor authentication](#multi-factor-authentication)
- [Account flows](#account-flows)
- [The boot check](#the-boot-check)
- [Smoke tests](#smoke-tests)
- [Schema snapshots](#schema-snapshots)
- [Visiting pages](#visiting-pages)
- [Tenants](#tenants)
- [Asserting on pages](#asserting-on-pages)
- [Groups, sorts, searches and counts](#groups-sorts-searches-and-counts)
- [Global search](#global-search)
- [Custom filters and the query builder](#custom-filters-and-the-query-builder)
- [Saved views](#saved-views)
- [Tables from other sources](#tables-from-other-sources)
- [Record stores](#record-stores)
- [Form input](#form-input)
- [Writing records](#writing-records)
- [The trash](#the-trash)
- [Uploads](#uploads)
- [Validation errors](#validation-errors)
- [Notifications and denied writes](#notifications-and-denied-writes)
- [Stale saves](#stale-saves)
- [Live fields](#live-fields)
- [Relationship select options](#relationship-select-options)
- [Actions](#actions)
- [Queued actions](#queued-actions)
- [Form actions](#form-actions)
- [Relation managers](#relation-managers)
- [Schema pages](#schema-pages)
- [Record pages](#record-pages)
- [Custom pages](#custom-pages)
- [Dashboards](#dashboards)
- [Widgets](#widgets)
- [Write events](#write-events)
- [Security events](#security-events)
- [Database notifications](#database-notifications)
- [Discussions](#discussions)
- [Collaborative fields](#collaborative-fields)
- [Realtime](#realtime)
- [Exports and imports](#exports-and-imports)
- [Reference](#reference)

## Introduction

You test a panel as you test the rest of a Laravel for Rust application: a feature test sends a request as some user, then asserts on the response. Every page of Halogen's is an Inertia response and every write is an HTTP request, so such a test reaches each decision that the server makes. `halogen::testing` is the panel's half of these tests, and it is typed by the application's own panels, models, resources, pages, actions and widgets. A test that names a column of the wrong model, an action that the resource or page doesn't have, or a widget whose data has no type doesn't compile, so the mistake shows before the test ever runs.

The module gives you:

- request helpers that carry a resource's handler names, such as `app.halogen().edit::<PostResource>(post.id)`: they know the panel's URLs, in the panel `Admin` or in another that `panel::<Write>()` names, under one of its tenants that `tenant(&publication)` names, a simple resource's modals, a nested resource's parent record and a cluster's path, and set a table's search, sort and filters through the model's columns, and its groups, sort levels, column searches, custom filters and query builder through the query string;
- `FormData`, typed input for whatever sends a form: a create or an update, a live field's change, the save of an option form, a record page or a schema page, the run of a form action;
- `update_column`, the write of an editable cell, and the helpers of a record's other pages: its relation managers and relation pages, and its record pages;
- `assert_halogen()`, which opens a Halogen page to assertions whose names are Filament's in snake case, such as `assert_can_see_table_records` and `assert_notified`, after it checks the page's props against the types its renderer is built from;
- `undo_url` and `toast_action_url`, which read the Undo and the Restore that a toast offers, for the request that its button sends;
- `save_view`, `update_view` and `delete_view`, the Views menu's requests, with `saved_views` and `saved_view` to read the views that a user may apply;
- the account flows' helpers: `with_multi_factor_challenge_passed` and the second factor's codes, `with_password_confirmed` for an action that asks the user to confirm it's them, `impersonated_by`, `impersonation_url` and `assert_impersonated_by` for an admin who acts as another user, and the email change's links;
- `post_message` and `post_page_message` with the discussions' notification, mail and broadcast assertions, and `start_draft` and `sync_draft` for a collaborative field's document;
- `assert_activity_logged` and `assert_activity_not_logged`, which read the [activity log](activity-log.md#testing) of the panel that the requests go to;
- `assert_panel_boots` and `assert_plugin_conforms`, the panel's boot checks in the form of tests, `assert_store_conforms`, which runs a record store through its contract, and `assert_renderer_conforms`, the test that a renderer's own crate runs against the renderer contract;
- `assert_resource_smoke`, a single call that opens a resource's list and pages, makes its writes, and makes sure that whatever the policy denies, the panel refuses;
- `assert_tenant_isolation` and `assert_tenant_owns`, which make sure that a tenant's requests reach nothing of another tenant's records, and that a tenant's creates belong to it;
- `assert_schema_snapshot`, which keeps in a file what each role sees of a resource;
- assertions that read the framework's fakes: its event fake for write and security events, its notification fake for database notifications, and its queue fake for exports and imports that go over the queue;
- `import_row`, `export_rows` and `export_rows_with`, which skip the file and the queue: the first writes a single row of an import, and the others read what an export would hold.

Test authorization end to end, as The Forge's feature tests do: log in a user of each role and send the request through the panel's routes. Whatever the browser does without asking the server, such as key bindings, the command palette, the column manager, the Views menu's dialogs, an optimistic change that rolls back and what a custom component draws, needs a browser test.

## Setting up

`halogen` itself ships the helpers; `Cargo.toml` needs no extra entry. In a test under `tests/`, import Halogen's prelude next to the framework's:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_open_the_posts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource::<PostResource>();
    Ok(())
}
```

A `#[laravel::test]` gets a fresh application, and the `refresh_database()` in `src/testing.rs` gives it a fresh database too. Factories, `acting_as` and the database assertions used here belong to the framework, and its [testing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/testing.md) covers them. A request without `acting_as` is a guest's, which the panel sends to its login page unless the panel lets guests in (see [Guest access](#guest-access)).

The generators start the tests of the code they write, in files under `tests/` that you extend as that code grows:

| Command | Writes |
|---|---|
| `halogen:install` | `tests/panel_boots.rs`, which runs the [boot check](#the-boot-check) |
| `make:halogen-resource --generate` | `tests/<records>_resource.rs`, such as `tests/posts_resource.rs`, with the resource's [smoke test](#smoke-tests) and [schema snapshot](#schema-snapshots) |
| `make:halogen-action` | `tests/<action>_action.rs`, which runs the action on a record, on a selection with `--bulk`, or with `--page` from the header of a schema or [custom page](#custom-pages), and asserts on its answer |
| `make:halogen-page` | `tests/<page>_page.rs`, which opens a schema page, and with `--form` saves it too |
| `make:halogen-plugin` | `tests/<plugin>_plugin.rs`, which asserts that the plugin [conforms](#the-boot-check) with the panel's renderer, whether its asset module is written for that renderer or, with `--element`, as custom elements |

The resource and action tests log in a user made by the user model's factory, and work on records made by the resource model's factory; the command warns when either model lacks a factory. `make:halogen-component`, `make:halogen-page --custom`, `--profile` and `--registration` write no test, with or without `--element`: a component's props reach the page that shows it, and that page's tests read them, while what the component draws needs a browser test.

## Multi-factor authentication

The framework's `acting_as` logs a user in without the panel's login, and so without its [challenge](panel.md#multi-factor-authentication), which the panel's logged-in routes then ask a user with a second factor for. `with_multi_factor_challenge_passed(&user)`, from `PassesMultiFactorChallenges`, seeds the request's session as the challenge leaves it, so that the request reaches the page: `app.halogen().index::<PostResource>().acting_as(&editor).with_multi_factor_challenge_passed(&editor)`. The Forge's factory turns an authenticator app on for every member of staff, so its tests send each request this way, through a helper of their own.

A test of the challenge itself logs in with the password, then answers it. `app_authentication_code(&user)` computes the code that the user's authenticator app shows at `laravel::now()`, from the secret stored in their row, and `email_authentication_code(&user)`, from `EmailAuthenticationCodes` on `mail::fake()`, reads the last code that the challenge mailed to them:

- `POST /admin/multi-factor-authentication/challenge` with `{ "provider": "app", "code": app_authentication_code(&editor) }` and the login's cookies logs the editor in, and a second request with the same code fails, since a code passes once;
- a recovery code passes once in place of a code, even when two requests send it at once;
- with the clock frozen by `app.freeze_time()`, a code passes once and an older one never: after a code passed, it and the code of the period before fail, while the code of the next period passes;
- the sixth answer in a minute waits, even when it is right.

The Forge's tests cover each provider, the set-up page that editors and admins meet until they turn one on, the profile's management, and the admins' reset of a colleague's factors. A passkey's ceremony needs an authenticator, which a feature test has none of.

## Account flows

The [account pages](panel.md#authentication-pages) are requests like any other, and the helpers below seed the session where a flow leaves its mark there, or read the links that a flow mails. Each flow dispatches its [security events](#security-events) through the event fake, which `assert_security_event` reads: `Registered`, `EmailChangeRequested`, `EmailChanged`, `EmailChangeReverted`, `PasswordConfirmed`, `PasswordConfirmationFailed`, `ImpersonationStarted` and `ImpersonationStopped`.

### Signing up

A panel with [registration](panel.md#registration) answers `GET {panel}/register` with its sign-up page, `Halogen/Auth/Register`, and `POST {panel}/register` with the guest's name, login, password, its confirmation and the page's own fields as JSON. A sign-up logs the new user in and redirects into the panel, or to the email verification prompt with `email_verification()`, and an `InvalidInput` that the page's `register` raises, such as a login that is taken, answers `422` with that field's error. The third sign-up in a minute from one address waits, as the login does.

### Password confirmation

An action that [requires a confirmation](panel.md#password-confirmation) runs only for a session that confirmed it's its user within the panel's timeout. `with_password_confirmed(&user)`, from `ConfirmsPasswords`, seeds the session as the confirm page leaves it, at the clock's time, so that the run goes through. Without it, a run sent as a visit, with the `x-inertia: true` header, is redirected to `{panel}/confirm-password`, and one that expects JSON answers `423`. A confirmation counts for its own user alone, so a session that confirmed another user's runs nothing, and `app.travel(..)` past the timeout makes the user confirm again. The confirm page itself takes `POST {panel}/confirm-password` with the `password`, or, for a user with a second factor on, the `code` of one they turned on; a wrong answer is a `422` on that field, and a right one returns to the page that the action ran from.

An admin at The Forge confirms before a colleague's role changes, and confirms again three hours later:

```rust,no_run,test_harness
use app::admin::actions::{ChangeRole, ChangeRoleInput};
use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn a_role_change_waits_for_the_admin_to_confirm(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let admin = User::factory().admin().create().await?;
    let writer = User::factory().author().create().await?;
    let promote = || ChangeRoleInput { role: Role::Editor };

    app.halogen()
        .call_action::<StaffResource, ChangeRole>(writer.id, promote())
        .acting_as(&admin)
        .with_multi_factor_challenge_passed(&admin)
        .header("x-inertia", "true")
        .await
        .assert_redirect_to("/admin/confirm-password");

    app.halogen()
        .call_action::<StaffResource, ChangeRole>(writer.id, promote())
        .acting_as(&admin)
        .with_multi_factor_challenge_passed(&admin)
        .with_password_confirmed(&admin)
        .header("x-inertia", "true")
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(writer.id).await?.role, Role::Editor);

    let later = app
        .halogen()
        .call_action::<StaffResource, ChangeRole>(writer.id, ChangeRoleInput { role: Role::Author })
        .acting_as(&admin)
        .with_multi_factor_challenge_passed(&admin)
        .with_password_confirmed(&admin);
    app.travel(3.hours().seconds(1));
    later.await.assert_status(423);
    Ok(())
}
```

### Impersonation

`ImpersonateAction`'s run answers an Inertia request with `409` and a signed link in `x-inertia-location`, where the switch happens, and `impersonation_url()`, from `AssertsImpersonation`, reads it from the response. A visit to the link by the user who ran the action logs the other user in and redirects into the panel, and `assert_impersonated_by(&admin)` checks that the session keeps the impersonator's key; anyone else who opens the link gets `403`. `DELETE {panel}/impersonation` stops, and `assert_not_impersonating()` checks that the key is gone. Each page of an impersonation carries `auth.impersonation.stopUrl`, which the banner posts to.

To start a request inside an impersonation without running the action, `impersonated_by(&admin)`, from `ImpersonatesUsers`, seeds the session as the link leaves it: `app.get("/admin").acting_as(&writer).impersonated_by(&admin)`. The Forge's admin acts as a writer from the Staff list and goes back:

```rust,no_run,test_harness
use app::admin::resources::StaffResource;
use app::models::User;
use halogen::action::ImpersonateAction;
use halogen::events::ImpersonationStarted;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_sees_the_panel_as_a_writer(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let admin = User::factory().admin().create().await?;
    let writer = User::factory().author().create().await?;

    let run = app
        .halogen()
        .call_action::<StaffResource, ImpersonateAction>(writer.id, ())
        .acting_as(&admin)
        .with_multi_factor_challenge_passed(&admin)
        .header("x-inertia", "true")
        .await;
    run.assert_status(409);
    let started = app
        .get(run.impersonation_url().as_str())
        .acting_as(&admin)
        .with_multi_factor_challenge_passed(&admin)
        .await;
    started.assert_redirect_to("/admin").assert_impersonated_by(&admin);
    assert_security_event::<ImpersonationStarted>(&events, |event| {
        event.actor == json!(admin.id) && event.impersonated == json!(writer.id)
    });

    app.delete("/admin/impersonation")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/admin")
        .assert_not_impersonating();
    Ok(())
}
```

### Email change

With [email change verification](panel.md#email-change-verification), the profile's save queues two emails instead of writing the address. `EmailChangeLinks` reads their links from `mail::fake()`: `email_change_verification_url("new@example.com")` is the last link queued to the new address, and `email_change_revert_url(&user)` the last notice's link to the user's address. A visit to the first, as the user, makes the address theirs and redirects into the panel, and another user who opens it gets `403`. A visit to the second, which needs no login, puts the old address back and goes to the login page. The Forge's tests change a staff member's address, take it back, and call off a change that waits:

```rust,no_run,test_harness
use app::admin::profile::{Profile, ProfilePage};
use app::models::User;
use halogen::events::EmailChanged;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{event, mail};

#[laravel::test]
async fn a_new_address_waits_for_its_owner(app: Application) -> laravel::Result<()> {
    let ada = create!(User::factory().author() { email: "ada@example.test" }).await?;
    let (mail, events) = (mail::fake(), event::fake());

    app.halogen()
        .submit::<ProfilePage>(
            FormData::new()
                .set(Profile::name, ada.name.clone())
                .set(Profile::email, "new@example.test")
                .set(Profile::current_password, Some("password".to_owned())),
        )
        .acting_as(&ada)
        .with_multi_factor_challenge_passed(&ada)
        .await
        .assert_redirect_to("/admin/profile");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "ada@example.test");

    app.get(mail.email_change_verification_url("new@example.test").as_str())
        .acting_as(&ada)
        .with_multi_factor_challenge_passed(&ada)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(User::find_or_fail(ada.id).await?.email, "new@example.test");
    assert_security_event::<EmailChanged>(&events, |event| event.actor == json!(ada.id));
    Ok(())
}
```

### Guest access

A request without `acting_as` is a guest's. On a panel with [guest access](panel.md#guest-access), `index` and `show` reach the lists and View pages that the resource's policy opens to guests, and `assert_halogen()` reads them as any other page: `auth.user` is `null`, the table offers no action, `canCreate` is `false`, and `panel.navigation` lists what a guest may open. Every other request of a guest, and a list or record that the policy refuses them, redirects to the login page, which `assert_redirect_to` checks, while a guest's request that expects JSON gets the refusal itself. Test what a guest reaches as part of the security of the panel, beside the users who may reach more.

## The boot check

During the application's boot, the panel goes over its renderer, resources, pages, clusters, dashboards and plugins. If anything is wrong, the boot fails a single time, and its report lists all the problems at once:

- the renderer: there is none, it was built for another schema version, or its bundle lacks a file that every renderer builds (`app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`) or the entry of a module that the page's import map shares;
- one of the application's asset modules written for some renderer that isn't the panel's;
- the panel's ID: an `.id::<W>()` that comes after pages, login pages, plugins or boot callbacks, which are bound to the panel they were added to, and a domain that isn't a host;
- the panel's tenancy: a tenant's setting without `tenant::<T>()`, a slug attribute of another model, guest access, a tenant domain that isn't a host with one `{tenant}` label or that comes with a slug attribute or a route prefix, a billing provider of another model than the tenants or whose page's slug a resource or a page takes, and a subscription that the panel, a resource or a page requires without a billing provider;
- two resources, pages, clusters or dashboards on one slug, or a slug that one of the panel's own routes takes, such as `login`; the home dashboard takes the panel's own path, and with it the slugs `actions` and `fields`, which its actions and options use;
- a home dashboard together with a `home_url`, which both claim the panel's own path, and a dashboard at a slug of its own without the `TITLE` that its page and sidebar item show;
- an empty label or title, among them those of a cluster, of a dashboard's filters and of its header actions, and a custom page whose `COMPONENT` is empty or lies in Halogen's own `Halogen/` namespace;
- a relationship field, filter or relation manager of a resource, or a relationship select among a dashboard's filters, whose related model has no resource in the panel;
- anything that a resource's builder rejects, such as a form field whose column isn't written as `Post::title`, a create that could leave a required column out, an invalid `regex`, a file field that keeps its files' names in a column that no field of the form writes, an editable column whose field the edit page's form doesn't write, a cursor-paginated table sorted by a nullable column or searched by relevance, a search mode beside a `search_using` method or on a client-side table, and a `count_limit` on a table that counts nothing;
- what a resource's record pages can't have: a sub-navigation that lists a page twice, a relation page whose manager shows for some owners only, and a record page with a file field, a `unique` rule or a relationship select, which need routes that a record page hasn't;
- what a [nested resource](resources.md#nested-resources) can't have, since its pages live under a parent record: a live field, a form action, a file field, a relationship select, a select whose options follow another field, an editable column, or a place in a cluster;
- what a store-backed resource's [store](#record-stores) can't serve: a page or an action that needs a capability the store doesn't name, a table that sorts, searches or filters in a way the store doesn't, a sort without the record's key, and a field that only a model's table can check, such as a unique one;
- what a dashboard's filters need and a dashboard hasn't: a `unique` rule, which needs a table, and a relationship select whose related model is unknown, so that no resource can serve its options;
- a widget that a resource shows in both its header and its footer on one page, and a dashboard's widget placed on a resource's page with `on`, since a dashboard shows each of its widgets;
- an action that its place can't run: a record action in the list's header, say, or a form action anywhere but a resource's create and edit forms and a submitting schema page's form, and an `ImpersonateAction` in a panel without `impersonation()`, which names the resource;
- [key bindings](actions.md#key-bindings) that clash on a page, the header of a schema page, a custom page or a dashboard among them: one binding for two actions, an action bound to one of the command palette's keys or to `?`, an action bound to `mod+s` on the create and edit pages, where `mod+s` saves the form, a bare Enter, and a bulk action with any binding;
- a live field anywhere but a resource's create and edit forms;
- an import, or an export that is queued or writes XLSX files, in a panel without `database_notifications`, which tell the user how an import went and link them to an export's file, and discussions without them, which notify through them;
- a social login without providers, with two providers of one name, or without the panel's login page, and an account page's slug that isn't one path segment;
- multi-factor authentication without a profile, where users turn it on and off; a global search that waits more than 5 seconds for the typing to stop, or that no key binding opens; an activity log's retention without its `activity_log::<S>()`; and a collaborative field without the panel's `collaboration_drafts::<S>()`;
- a panel locale that has no messages, messages for keys that Halogen doesn't define, a time zone missing from the IANA database, and an application catalog that lacks one of the panel's locales or a message for one of its keys;
- a plugin built for another schema version, two plugins that share an ID, a component that a plugin or the application renders without listing it in a module for the panel's renderer or in a custom-element module, an asset module that lists another schema version, and an embedded module in Halogen's namespace `halogen` or in a renderer's `halogen-{id}`;
- a render hook whose component is empty or whose props don't serialize to JSON, and a stylesheet that is neither a path of the public directory nor a URL on an origin that the Content Security Policy allows in `style-src`;
- from the application's configuration: a files disk that is public or not configured, a plugin's config section that isn't set, and an asset module, a stylesheet or a host theme with no file in the public directory.

The application's boot also fails when two of its [panels](panel.md#several-panels) of one user type share an ID, and when two panels share a domain and a path, naming both. Each panel checks every place with the actions of every panel in it, those that a place adds for [one panel alone](actions.md#a-resource-or-a-page-that-several-panels-share) included, so an action is checked whichever panel shows it.

A nested resource's exports and imports, bulk actions, list header actions, relation managers, sub-navigation of its own, widgets, navigation badge and soft deletes fail to compile rather than to boot.

```text
the panel at `/admin` can't boot:
- PostResource and ArticleResource share the slug `posts`, so only the first would be reachable: give each its own
- the `posts` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

`assert_panel_boots(&panel)` panics with that same report, for a panel of any ID type. In a `#[laravel::test]`, it reads the application's configuration as the boot does, so a plugin's config section that isn't set fails, and so do the panel's files that the public directory doesn't have. Outside an application, it runs every check that the code alone decides, and the plugins register with their default config sections. `halogen:install` puts the call in `tests/panel_boots.rs`, in a `#[laravel::test]`, so `cargo test` finds a mistake before any deploy does; an application with several panels calls it for each.

`assert_plugin_conforms::<User, P, R>()` tests the plugin `P` on its own, in a panel of its own whose user model is `User` and whose renderer is `R`, such as `halogen_react::React`. The plugin conforms when it targets this Halogen's schema version, boots with its default config section, lists every component that it renders in one of its modules for `R` or in one of its custom-element modules, and gives each of its resources and render hooks a schema that survives a round trip through the schema types that renderers are generated from. A plugin whose components are all custom elements conforms with every renderer, as The Forge's Redirects does, whose sidebar notice is a custom element.

```rust,no_run,test_harness
use app::admin::plugins::Redirects;
use app::models::User;
use halogen_react::React;
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}

#[test]
fn the_redirects_plugin_conforms() {
    halogen::testing::assert_plugin_conforms::<User, Redirects, React>();
}
```

No database is read during the boot check. Comparing the resources with the database is the job of [`halogen:doctor`](deployment.md#checking-a-release): a test that runs `app.command("halogen:doctor --strict").await.assert_successful()` fails whenever the doctor reports a problem in any of the application's panels.

### A renderer's contract

A renderer lives in a crate that implements `halogen::Renderer`, and that crate tests the renderer against the contract with `halogen::testing::assert_renderer_conforms::<R>()`, as `halogen-react` tests `React`. The assertion passes when:

- it has a plain name as its ID, such as `react`;
- it declares this Halogen's schema version as its `SCHEMA`;
- `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses are all in its bundle;
- each shared module of the import map, whether Halogen's or the renderer's own, exists in the bundle as a file and in its manifest as an entry;
- the generators find a stub of it under every name that the contract lists: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`;
- its npm `PACKAGE` holds the file that its `STYLESHEET` names.

Otherwise it panics, listing each breach. A bundle built without one of its entries thus fails in the renderer's own test suite, long before a panel boots with it.

## Smoke tests

`assert_resource_smoke::<PostResource>(&app, &user, denied, factory)` exercises a whole resource in one call. `factory` makes its records, as `async || Post::factory().create().await` does, and `user` must hold every ability under the policy. Logged in as `user`, the test:

- opens the list on each tab, under each filter, and sorted both ways by each sortable column: a ternary filter at both its values, a select filter at its first option, a relationship filter at its first related record, a date filter at its widest range, and any other filter at `1`, which turns a query filter on and lists a soft-deleting resource's trash with its other records;
- visits the create page and, after it, the edit page of a record, or for a [simple resource](resources.md#simple-resources), its list with the create modal and then the record's edit modal open;
- submits the edit page's own input for that record, and expects to be sent back to the edit page, or on to the View page or the list if the panel or the resource [sends saves there](resources.md#after-a-save), or back to a simple resource's list;
- runs `DeleteAction` on it and expects the list, after which the record's edit page must answer `404`, or, for a resource that [soft-deletes](resources.md#soft-deletes) its records, the list must leave the record out;
- creates a record from the deleted one's values as the create page's form would submit them, with every password field filled in and no upload, then expects a redirect to the created record's page, or to the list when the panel or the resource sends creates there, or back to a simple resource's list with its create modal open.

The users in `denied` must each be missing an ability, whether the resource's policy or the panel's withholds it. For every one of them, the test makes a fresh record with `factory`, learns from the policy what that user is refused on it, and checks that the panel refuses precisely those things, or all of them when the list answers the user `403`:

| Denied ability | What the panel must refuse |
|---|---|
| `view_any` | The list, with `403` |
| `create` | The create page and a create |
| `update` | The edit page and a save |
| `delete` | `DeleteAction`, after which the record's edit page still opens for `user` |

Refusing a page means answering `403`, or `404` when `Access::deny_as_not_found` hides the record or the query scope excludes it. Refusing a create or a save means the same answers, or a redirect back to the sending page.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_run_the_posts_that_viewers_read(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;
    // A post's author is the staff member who writes it, so the smoke test's posts are the editor's.
    let post = async || Post::factory().for_(Post::user, &editor).create().await;
    assert_resource_smoke::<PostResource>(&app, &editor, [&viewer], post).await
}
```

When a step fails, the panic names it, with the status, the location and the opening of the response's body: "the `posts` smoke test failed at an update with the edit page's input, which answered 422". All a smoke test shows is that the resource works at all; what each field, column and action does belongs in tests of its own next to it. As `make:halogen-resource --generate` writes it, the smoke test denies nobody, so add denied users as soon as the policy refuses anyone.

A [nested resource's](resources.md#nested-resources) pages need a parent record, which the smoke test has no way to make, so it doesn't cover one. Test a nested resource's pages through [`under`](#where-a-resources-pages-live), as The Forge tests a meetup's agenda.

## Schema snapshots

`assert_schema_snapshot::<PostResource>(&user, role)` holds a resource, as one role sees it, against a file that belongs to that role in your crate: `tests/snapshots/<slug>.<role>.json`, such as `tests/snapshots/posts.admin.json`. The role's view is the schema that the resource's pages send the user, the form and the list's table, minus every field, column and action that `visible_to` withholds. The options of a relationship filter are records rather than part of that view, so they stay out of the snapshot. `role` gives the file its name; it can be anything that serializes as a string, such as the application's `Role` enum, and anything else panics.

When the file is missing or differs, the assertion writes it and fails, naming it, for you to review the diff and commit it. A field that only admins see changes `posts.admin.json` alone, and a field that a role loses shows in that role's file. With a test for each role, one run refreshes every stale file:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_writers_fees(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    assert_schema_snapshot::<PostResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn editors_see_no_fee(_app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    assert_schema_snapshot::<PostResource>(&editor, Role::Editor).await
}
```

Before the comparison, the snapshot is redacted, so that it reads the same on every run and every machine:

| In the schema | In the snapshot |
|---|---|
| A URL that starts with the application's URL, `APP_URL` | `{APP_URL}`, as `{APP_URL}/admin/posts` |
| A date and time, such as a default of the current time | `[timestamp]`; a plain date stays |
| The default that a field's `default_with` gives the user who opens the page, such as their own key | `[default_with]` |
| The value under a key that names a CSRF token, a password, a secret or an API key: a key ending in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey`, in any case and with or without `_` and `-`, such as `_token`, `csrfToken`, `client_secret` or `api_key` | `[redacted]` |
| The `signature` parameter of a URL | `signature=[redacted]` |

`make:halogen-resource --generate` writes its snapshot test for one role, `"user"`; turn it into one test per role of the application.

## Visiting pages

`app.halogen()` returns a `TestPanel` for the panel `Admin`, at the path that it registered, `/admin` unless `Panel::path` gives another. `app.halogen().panel::<Write>()` turns it to the panel `Write` instead: its requests go to that panel's own path and, for a panel on a [domain](panel.md#domains), to its host, and the assertions that read a panel's [activity log](activity-log.md#testing) read that panel's. `tenant(&publication)` after either sends the requests under one of the panel's [tenants](#tenants). One test thus reaches each of the application's [panels](panel.md#several-panels) as their users do, and runs one action in each of them (see [In several panels](#in-several-panels)). Its helpers take the resource or the page as a type parameter, and return the framework's `TestRequest`, which you authenticate and send like any other request.

Before sending the request, give the table the state that its controls would give it, as Filament's `searchTable`, `sortTable` and `filterTable` do:

| Helper | Adds |
|---|---|
| `search("rust")` | `search=rust` |
| `sort(Post::title, SortDirection::Desc)` | `sort=-title` |
| `sort_relationship(Post::user, User::name, SortDirection::Asc)` | `sort=user__name`, for the relation column that shows the author's name |
| `sort_computed("name", SortDirection::Asc)` | `sort=name`, for the computed column that `TextColumn::computed` names |
| `filter(Post::published, true)` | `filter[published]=true`; a list adds each of its values, as `filter[stage][]=draft`, and a date filter takes its range as text, `from..until` with either end left out, as `"2026-01-01..2026-01-31"`, or with times once the filter takes them, as `"2026-01-01T09:00..2026-01-01T17:30"` |
| `filter_relationship(Post::category, news.id)` | `filter[category]=…`, the related record that a relationship filter picks |
| `filter_named("mine", true)` | `filter[mine]=true`, for a query filter that the resource's `#[filter("mine")]` method applies, or a filter renamed with `name`; an object sets each of its keys, as a [custom filter's form](#custom-filters-and-the-query-builder) or a query builder's rules do |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2`, or any other pairs, each one encoded, brackets included, such as a group, `group=stage`, sort levels, `sort=-stage,title`, a tab, `tab=scheduled`, a column's own search, `search_columns[email]=tran`, and the trash's filter, `filter[trashed]=0` |

The typed helpers, `sort`, `sort_relationship`, `filter` and `filter_relationship`, accept only the model's own columns and relations. Naming another model's column, mixing two models' columns in one query string, or asking for another model's list afterwards is a compile error. Computed columns and query filters name no column, so their helpers take text. A sort of several levels, a group and a tab are one value each, which `query` sets. `SortDirection` comes with the prelude.

An author at The Forge reaches their own posts and nobody else's, so their search finds only theirs:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authors_see_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let tips = create!(Post::factory().published() { user: &author, title: "Rust tips" }).await?;
    let traps = create!(Post::factory() { user: &author, title: "Rust traps" }).await?;
    let theirs = create!(Post::factory() { title: "Rust news" }).await?;

    app.halogen()
        .search("rust")
        .sort(Post::title, SortDirection::Desc)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_table_column_exists(Post::title)
        .assert_table_filter_exists("published")
        .assert_count_table_records(2)
        .assert_can_see_table_records([tips.id, traps.id])
        .assert_can_not_see_table_records([theirs.id])
        .equals("records.data.0.title", "Rust traps");

    app.halogen()
        .filter(Post::published, true)
        .filter(Post::stage, Stage::Ready)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_can_see_table_records([tips.id]);

    app.halogen()
        .filter_named("mine", true)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_can_not_see_table_records([theirs.id]);

    app.halogen()
        .edit::<PostResource>(traps.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_form_field_exists("title")
        .equals("record.title", "Rust traps");
    Ok(())
}
```

For the framework's `from` and for `submitted_from`, `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` give each page's URL.

### Where a resource's pages live

The helpers build each URL from the resource's slug, and follow the resource wherever its pages live:

- **A simple resource** creates and edits its records in a modal over its list, and has no create or edit page (see [Simple resources](resources.md#simple-resources)). `create_url` and `edit_url` give the list's URL with the modal open, `/admin/tags?create=1` and `/admin/tags?edit={key}`, and `create` and `edit` visit it. The list then sends what the modal starts from as `recordModal`, with the record under `recordModal.record` for an edit, and the [field states](#field-states) read the modal's form as the edit page's. A save from the modal goes back to the list, as [Writing records](#in-a-simple-resources-modal) shows.
- **A resource in a [cluster](resources.md#a-resource-in-a-cluster)** has the cluster's path in its slug, so `index::<RedirectResource>()` lists The Forge's redirects at `/admin/website/redirects`, and a page that joins a cluster opens under it as well: `page_url::<SettingsPage>()` is `/admin/website/settings`. The page's `breadcrumbs`, or a resource's `resource.breadcrumbs`, start with the cluster's, and its `subNavigation` lists the cluster's members that the user may open.
- **A [nested resource](resources.md#nested-resources)** lives under a record of its parent, which `under::<MeetupResource>(meetup.id)` names before the resource's helper. `app.halogen().under::<MeetupResource>(meetup.id).index::<AgendaItemResource>()` lists a meetup's agenda at `/admin/meetups/{meetup}/agenda-items`, and the helpers that follow, such as `edit`, `update` and `call_action`, reach that meetup's slots alone.

A slot of another meetup is not found under this one: its pages and its actions answer `404`, and a save sent `from` the agenda goes back there with a danger toast, "The record no longer exists, so nothing was saved.":

```rust,no_run,test_harness
use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::models::{AgendaItem, Meetup, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_meetups_agenda_holds_its_own_slots(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let hanoi = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let saigon = create!(Meetup::factory() { title: "Rust Saigon" }).await?;
    let doors = create!(AgendaItem::factory() { meetup: &hanoi, title: "Doors open" }).await?;
    let keynote = create!(AgendaItem::factory() { meetup: &saigon, title: "Keynote" }).await?;

    app.halogen()
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("resource.slug", format!("meetups/{}/agenda-items", hanoi.id))
        .assert_can_see_table_records([doors.id])
        .assert_can_not_see_table_records([keynote.id]);

    let under_saigon = app.halogen().under::<MeetupResource>(saigon.id);
    under_saigon
        .edit::<AgendaItemResource>(doors.id)
        .acting_as(&editor)
        .await
        .assert_not_found();
    under_saigon
        .call_action::<AgendaItemResource, DeleteAction>(doors.id, ())
        .acting_as(&editor)
        .await
        .assert_not_found();
    Ok(())
}
```

## Tenants

`tenant(&publication)` sends the requests that follow under one of the tenants of a panel with [tenants](panel.md#tenancy), after `app.halogen()` or `panel::<Write>()`. The helpers then build each URL under the tenant, as the route of the tenant's home spells it: `/admin/forge`, `/admin/{slug}` with the panel's `tenant_slug_attribute`, or `/admin/publication/forge` with its `tenant_route_prefix`, and the panel's path on the tenant's own host, as `http://forge.example.com/admin`, with a [tenant domain](panel.md#tenant-domains). `app.halogen().tenant(&forge).index::<PostResource>()` lists The Forge's posts. A tenant that the user doesn't belong to answers `404` to every page and write, as one that doesn't exist does, and the panel's own path redirects to the user's default tenant.

Two functions hold a tenant-owned resource to its tenant. Each finds the panel that registers the resource, and sends its requests as the user under their own tenant, past their multi-factor challenge:

- `assert_tenant_isolation::<PostResource, _>(&app, &editor, &forge, &post)` takes `post`, a record of another tenant, and sends every request of the panel that could reach it: the list, and the list searched for the record's title, which must leave it out; its View and edit pages, which must answer `404`; its update with its own values changed and a Precognition request of it, `DeleteAction` and `DeleteBulkAction` on it, which must write nothing and answer no success; a create of each of the resource's relation managers under it, which must answer `404`; the options of every relationship field and filter of the panel's resources that relate to the record's model, which must leave it out, searched for its title or not; an upload to the resource's first file field for its edit page, which must be refused; an export of its key alone, which must export no row; and the global search for its title, which must find no link to it. Once every request is sent, the record must be as it was stored before them, and the model must hold as many records.
- `assert_tenant_owns::<PostResource, _>(&app, &editor, &forge, forged, foreign)` creates records under the user's own tenant. `forged`, a create whose ownership column names another tenant, as `FormData::new().set(Post::title, "Ours").set(Post::publication_id, anvil.id)`, must save one record, which the list under the user's tenant counts, since the panel takes the column from the request's tenant. Each of `foreign`, a create with a relationship value of another tenant, as a category of The Anvil, must be refused with a validation error and save nothing.

Both read the records as the database stores them, past every query scope and tenant, through the `StoredRecords` that the model's `halogen::columns!` line implements, so a request that wrote anything fails the assertion even when the panel no longer shows the record. A [store-backed resource](#record-stores)'s row type implements `StoredRecords` itself, from the store's own records. A failure names the request and what it reached, as "under another tenant, the `posts` record's edit page answered 200 OK".

A panel that [requires a subscription](panel.md#billing) answers an unsubscribed tenant's visit and form's write with `303` to its billing page, which `assert_redirect_to` checks, and its request that expects JSON with `402`. The toast that says why shows on the next page that the session reaches, which a request with `with_cookies_from(&visit)` opens, and `assert_notified(Status::Warning, ..)` reads. The billing provider of a test is the application's own type, which answers `is_subscribed` from the test's data.

## Asserting on pages

Like the framework's `assert_inertia()`, `response.assert_halogen()` reads the Inertia page out of the response, and it gives back an `AssertableHalogenPage`. Prefer it to `assert_inertia().component("Halogen/…")`, whose `component` expects a page file in your `resources/js/pages`, whereas Halogen's pages come in the bundle of the panel's renderer. A redirect has no page in it, and `assert_halogen()` panics on one, giving its status and where it leads; `follow_redirects()` gets the request to the page at the end.

On one of Halogen's own pages, the props get checked on the way. `halogen::schema::props` has a type for each such page, as `ResourcesIndexProps` for `Halogen/Resources/Index`, `ResourcesRelatedProps` for a relation page's `Halogen/Resources/Related` and `DashboardProps` for `Halogen/Dashboard`, which the renderer's TypeScript types are generated from, and the props have to deserialize as that type, with no keys but the type's and the framework's. Rename a prop on the server or in its type, and every test that reads the page fails, as the renderer's type check does. After a partial reload, the page holds only the props that the reload requested. The application's own pages, a [custom page](#custom-pages) for one, carry props that no type describes, and those go unchecked.

`resource::<PostResource>()` compares the slug of the page's resource with the resource's own, and from that point the chain is typed by it. Assertions that name a model column then take the column itself, such as `assert_table_column_exists(Post::title)` and `assert_has_form_errors([Post::title])`, and refuse to compile with another model's. Fields, filters and entries are named in text: a field can be one of the resource's [extra inputs](resources.md#extra-inputs), a filter a query filter or a relation's, and an entry a relation's column, as `user__name`, or a computed state.

On the page and its table:

| Assertion | Passes when |
|---|---|
| `component("Halogen/Resources/Index")` | The page's component is that one; no page file is looked for. |
| `resource::<PostResource>()` | The page belongs to the resource, which types the page from then on. |
| `assert_can_see_table_records([keys])`, `assert_can_not_see_table_records([keys])` | The rows include, or leave out, those route keys: ids, or slugs for a model routed by slug. |
| `assert_count_table_records(2)` | The table matches that many records: the paginator's `total`, or the rows of the page under simple and cursor pagination, which count nothing (see [Counts](#counts)). |
| `assert_table_column_exists(Post::title)` | The table has the column. Needs `resource`. |
| `assert_computed_column_exists("name")` | The table has the computed column that `TextColumn::computed` names. Needs `resource`. |
| `assert_table_filter_exists("published")` | The table has the filter, named after its column or relation, a query filter, a custom filter, a query builder or the trash's `trashed`, or renamed by `name`. |
| `saved_views()`, `saved_view("My drafts")`, `assert_saved_view_missing("My drafts")` | The first two return the views that the user may apply, all of them or the one of that name; the last passes when the user may apply no view of that name (see [Saved views](#saved-views)). |

On the form and the entries:

| Assertion | Passes when |
|---|---|
| `assert_form_field_exists("title")`, `assert_form_field_does_not_exist("featured")` | The form has the field, inside a layout or not, or lacks it, as it lacks a field that `visible_to` keeps from the user. |
| `assert_form_field_hidden("published_at")`, `assert_form_field_visible(..)` | The page starts with the field hidden, or shown (see [Field states](#field-states)). |
| `assert_form_field_disabled("canonical_url")`, `assert_form_field_enabled(..)` | The page starts with the field disabled, or enabled. |
| `assert_form_field_read_only("reviewer_id")` | The field is read-only: through `read_only`, through `editable_by` for a user whom the policy doesn't let change it, or because the record's [form is locked](resources.md#locking-the-form). |
| `form_field("title")` | Returns the field's props, as `form_field("title")["maxLength"]`. |
| `assert_has_form_errors([Post::title])`, `assert_has_no_form_errors()` | The page shows validation errors on the fields of those columns, or no errors (see [Validation errors](#validation-errors)). A tuple takes columns of different types. The first needs `resource`. |
| `assert_infolist_entry_exists("word_count")`, `assert_infolist_entry_hidden("created_at")`, `assert_infolist_entry_state("title", "Hello")` | The page has the entry, hides it, or shows that state in it (see [Entries](#entries)). |

On actions and their runs:

| Assertion | Passes when |
|---|---|
| `assert_record_allowed(RecordAbility::Update, key)`, `assert_record_forbidden(RecordAbility::Delete, key)` | The list lets the user view, update or delete the record, or doesn't, by the policy. |
| `assert_record_action_visible::<Publish>(key)`, `assert_record_action_hidden::<DeleteAction>(key)` | The record shows the action, or hides it (see [Actions on the page](#actions-on-the-page)). |
| `assert_record_action_enabled::<Approve>(key)`, `assert_record_action_disabled::<MarkAsSpam>(key, tooltip)` | The record shows the action enabled, or disabled with that tooltip. |
| `assert_record_action_has_url(&open_original(), key, url)` | The record's URL action opens `url`. |
| `assert_bulk_action_visible::<PublishSelected>()`, `assert_bulk_action_hidden::<..>()` | The list offers the bulk action for its selection, or doesn't. |
| `assert_header_action_visible::<EditAction>()`, `assert_header_action_hidden::<..>()` | The header of the resource's list, create, edit or View page shows the action, or hides it. |
| `assert_page_action_visible::<PurgeCache>()`, `assert_page_action_hidden::<..>()` | The header of a schema page, a custom page or a dashboard shows the action, or hides it. |
| `assert_action_has_label::<ChangeAuthor>("Change author")`, `assert_action_has_color::<MarkAsSpam>(Color::Warning)` | The action has that label or color, wherever the page lists it. |
| `assert_action_halted()` | The action that led to the page halted with a danger toast (see [Halted runs](#halted-runs)). |
| `assert_outcome(key, Outcome::Rejected)`, `bulk_outcome()` | The bulk run that led to the page did that with the selected record; the second returns the run's outcome for every selected record (see [Each record's outcome](#each-records-outcome)). |
| `assert_partial()` | The run that led to the page did part of its work, with a warning toast. |

On toasts and widgets:

| Assertion | Passes when |
|---|---|
| `assert_notified(Status::Success, "Post saved")`, `assert_notification(notification)`, `assert_not_notified()` | One of the page's toasts has that status and title, or is exactly that notification, or the page has no toast (see [Notifications and denied writes](#notifications-and-denied-writes)). |
| `undo_url()`, `toast_action_url("restore")`, `assert_no_toast_action("restore")` | The first two return the URL that a toast's Undo, or its action of that name, posts to, and panic when no toast offers it; the last passes when no toast offers the action (see [Undoing a run](#undoing-a-run) and [The trash](#the-trash)). |
| `assert_widget_visible::<WriterFees>()`, `assert_widget_hidden::<..>()`, `widget_data::<W>().await` | The page shows the widget, or hides it; the last returns the widget's data, typed by its content (see [Widgets](#widgets)). |

Since each assertion hands the page back, they chain, mixed with the framework's `equals`, `has`, `has_count` and `missing`, such as `equals("record.title", ..)` on an edit page. The page dereferences to the framework's `AssertablePage` for the rest, such as `prop`, `flash` and `missing_flash`. `reload_only(&["…"])` asks again for just the props it names, the way a lazy section, a widget, a poll, an action's modal or a simple resource's modal does, and gives the reloaded page.

`form_field` returns what the page tells the browser about a field, such as whether it is required and how long it may be:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_title_is_required_and_short(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    let page = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let title = page.form_field("title");
    assert_eq!(title["required"], true);
    assert_eq!(title["maxLength"], 255);
    Ok(())
}
```

### Readable failures

The panic of a failed assertion opens with the response and ends with the expectation. On the first line come the status and either the message of an error page or, when there isn't one, the title of the first toast. Then the component and the URL, the expectation, and finally the props, leaving out the `translations`, `panel` and `head` that all pages share. When the policy refused the page, the first line says so:

```text
403 Forbidden: Only editors change the settings.
`Halogen/Error` at /admin/website/settings

expected the Halogen page `Halogen/Pages/Show`, but it's `Halogen/Error`

props, without translations, panel, head:
{
  "auth": { … },
  "error": { "message": "Only editors change the settings.", "status": 403 },
  …
}
```

An assertion that can't find a column, field, entry, action or widget on the page names the ones it did find: "expected the page to show the widget `writer-fees`, but it shows [\"audience-overview\", \"posts-by-category\"]".

### Field states

What these assertions see is the form as the browser draws it at first. A field, or the layout that holds it, is hidden by `hidden_on` and `visible_on` according to the page's operation, which is create, edit or View; the list counts as create, since the create page's form comes with it, and as edit when a simple resource's list opens its edit modal on a record. `disabled` and `disabled_on` work the same way to disable a field. `visible_when`, `hidden_when` and `disabled_when` run as they do in the browser, against the form's starting values: the record's on the edit and View pages and in an edit modal, the defaults on the create page. Because a hidden, disabled or read-only field submits nothing, it reads as `null` to the conditions of other fields.

A field that `visible_to` withholds isn't on the user's pages at all, which is what `assert_form_field_does_not_exist` checks; `assert_form_field_hidden` fails unless the field is on the page.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_publication_date_follows_the_toggle(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let published = create!(Post::factory().published() { user: &author }).await?;

    app.halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_form_field_hidden("published_at")
        .assert_form_field_disabled("canonical_url");

    app.halogen()
        .edit::<PostResource>(published.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_form_field_visible("published_at");
    Ok(())
}
```

### Entries

The [entries](entries.md) that these assertions read are a View page's infolist, or on other pages the entries among the form's components, in layouts or outside them. Name an entry after its column, as `title`, after its relation's column, as `user__name`, or by what `TextEntry::state` calls it, as `word_count`. `assert_infolist_entry_hidden` passes when `hidden_on` or `visible_on` removes the entry, or its layout, on the page's operation, and `assert_infolist_entry_state` checks the entry's value, the record's column or the entry's `state`, against the one you expect.

Entries in a lazy section come in a separate request when the section scrolls into view. `assert_infolist_entry_state` won't read them, and tells you where to look instead: `reload_only(&["lazyEntries.activity"])` fetches the section's prop, and `lazyEntries.activity.values.word_count` holds the value.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::action::EditAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_view_page_shows_the_post(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello", content: Some("<p>One two three</p>") }).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.assert_infolist_entry_state("title", "Hello")
        .assert_infolist_entry_exists("word_count")
        .assert_header_action_visible::<EditAction>();
    view.reload_only(&["lazyEntries.activity"])
        .await
        .equals("lazyEntries.activity.values.word_count", 3);

    app.halogen()
        .create::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_infolist_entry_hidden("created_at");
    Ok(())
}
```

### Actions on the page

For each row, the list tells the table which abilities the policy grants, and `assert_record_allowed` and `assert_record_forbidden` read them: `view`, `update` and `delete`. A restore and a permanent delete aren't among them, so assert those through the state of `RestoreAction` and `ForceDeleteAction` on the record, as [The trash](#the-trash) does; `RecordAbility::Restore` and `ForceDelete` make the two assertions panic and say so. The assertions on record actions take the action as a type and the record by its route key, and look at the record's row on the list or the header of its edit and View pages. Each action there is shown, hidden or disabled. Its `visible` closure or its policy can hide it; its `disabled` closure can disable it, and so can its policy under `authorization_tooltip`, which turns the denial into the tooltip. Pass `assert_record_action_disabled` that tooltip, or `None` if there is none. A URL action such as "Open original" isn't a type but a value, so `assert_record_action_has_url` receives it the way the resource's `record_actions` adds it.

A bulk action is visible when the selection bar would offer it: the toolbar lists it, inside a group or on its own, and at least one record on the page allows it. `assert_header_action_visible` reads the header of any of the resource's pages, with the [resource actions](actions.md#resource-actions) of the list and the create page and the record actions of the edit and View pages, each there when the policy lets the user run it. `assert_page_action_visible` reads the header of a schema page, a custom page or a dashboard, where the [page actions](actions.md#page-actions) appear that their `authorize` allows and their `visible` keeps. `assert_action_has_label` and `assert_action_has_color` look through all the page's lists of actions, groups included: rows, toolbar, the table's header and the page's own. Each reads the page of the panel that the request went to, so an action that a place shows in [one panel alone](actions.md#a-resource-or-a-page-that-several-panels-share) is visible there and missing from the others.

Everyone on The Forge's staff can read the comment queue, yet only moderators and editors may act on it, so an author finds "Mark as spam" disabled and is told why:

```rust,no_run,test_harness
use app::admin::actions::{Approve, ApproveSelected, MarkAsSpam};
use app::admin::resources::CommentResource;
use app::models::{Comment, Post, User};
use halogen::Color;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_see_why_they_moderate_nothing(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let author = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;
    let comment = create!(Comment::factory() { post: &post }).await?;

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_enabled::<MarkAsSpam>(comment.id)
        .assert_action_has_label::<MarkAsSpam>("Mark as spam")
        .assert_action_has_color::<MarkAsSpam>(Color::Warning)
        .assert_bulk_action_visible::<ApproveSelected>();

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Approve>(comment.id)
        .assert_record_action_disabled::<MarkAsSpam>(comment.id, Some("Only moderators and editors moderate comments."));
    Ok(())
}
```

## Groups, sorts, searches and counts

A table's [groups](columns.md#grouping) come with its schema, under `resource.table.groups`, and the list groups its records by the one that `group` names in the query string: `query([("group", "stage")])`, or `-stage` for the groups from the highest value down. The server orders the records by the group first and by the sort within each group, so a group's rows stay together from one page to the next. The page answers with what it applied:

- `query.group` holds the group's `name` and whether it is `descending`, and is `null` when the list is ungrouped, as it is for an empty `group` and for a group that the table doesn't offer;
- `groups` lists the groups on this page, each with its `key`, its `title`, the position of its first row among the page's records in `start`, and the `count` of its rows on the page.

The sort takes up to five levels, `sort=-stage,title`, and `query.sort` lists those that the table sorts by, each with its `name` and whether it is `descending`; the server drops a level that the table doesn't offer and keeps the others. A column that the table searches on its own takes `search_columns[email]=..`, and `query.searchColumns` holds the searches that the list ran, keyed by column, without those of columns that have no search of their own. At The Forge, editors plan the week from the posts grouped by stage, in the order of the newsroom's workflow:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_weekly_plan_groups_the_posts_by_stage(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    for (title, stage) in [("Ready one", Stage::Ready), ("Pitch one", Stage::Pitch), ("Pitch two", Stage::Pitch)] {
        create!(Post::factory() { user: &editor, title: title, stage: stage }).await?;
    }

    app.halogen()
        .query([("group", "stage"), ("sort", "-title")])
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("query.group", json!({ "name": "stage", "descending": false }))
        .equals("query.sort", json!([{ "name": "title", "descending": true }]))
        .equals("groups.0", json!({ "key": "pitch", "title": "Pitch", "start": 0, "count": 2 }))
        .equals("groups.1", json!({ "key": "ready", "title": "Ready", "start": 2, "count": 1 }))
        .equals("records.data.0.title", "Pitch two");
    Ok(())
}
```

### Searches

A table's [search mode](columns.md#search-modes) decides how `search` finds its records, and the same request reaches each mode. A full-text search orders the records by relevance when the query names no sort, and each database ranks in its own way, so a test that checks the order of a full-text search's records sets a `sort`. A search engine's mode reads a bounded number of the keys that the engine finds; when it finds more, the page's `searchCapped` is `true`, and the total counts the keys that the list read.

### Counts

A table that pages by number counts its records, and `assert_count_table_records` reads that count, the paginator's `total`. A page that the pager turns to carries the total in its URL as `total`, which the server takes rather than counting again, so a test of a deep page sends it too: `query([("page", "210"), ("total", "10001")])`.

A table with a [count limit](columns.md#counting-the-records) counts up to the limit and no further. Past it, `records.total` is the limit plus one, as `10001` for `count_limit(10_000)`, which the pager shows as "10,000+", and `resource.table.countLimit` holds the limit. A search or a filter that brings the list under the limit gives the exact total, and a `last_page` with it. The Forge's subscribers list counts its first 10,000 readers this way, and its test counts the queries too, through the framework's `laravel::db::listen`.

## Global search

`global_search("release")` asks the panel's [global search](resources.md#global-search) what it finds for the user, and `assert_global_search()`, from `AssertsGlobalSearch`, reads the answer's groups:

- `assert_global_search_result::<PostResource>(post.id)` and `assert_global_search_result_missing::<PostResource>(post.id)` check one record;
- `assert_global_search_result_url::<PostResource, _>(post.id, ResourcePage::View(&post.id))` checks where its result leads;
- `assert_global_search_group::<SubscriberResource>()` and `assert_global_search_group_missing::<SubscriberResource>()` check a resource's whole group, as for a user whom its policy doesn't let list its records.

The Forge's tests search as each role, so an author finds their own posts and no one else's, and a moderator finds no subscriber.

## Custom filters and the query builder

A [custom filter](filters.md#custom-filters) sends the fields of its form under its name, as `filter[reading_time][min]=5`. `filter_named("reading_time", json!({ "min": 5, "max": 10 }))` sets them, and the resource's `#[filter]` method receives them once the form's rules accept them. A value that the rules refuse leaves the list unfiltered, as though the filter were off. The chips of the custom filters that apply arrive in the page's `filterIndicators`, keyed by filter name, each with its `label`, whether it is `removable`, and the `field` that removing it clears.

A [query builder](filters.md#the-query-builder) reads its rules from `filter[builder]`, keyed by their positions. `filter_named` takes them keyed the same way, as an object whose keys are the positions, each rule with its `constraint`, `operator` and `value`, and each "or" block as `or`, whose groups are keyed by position too. A list of rules goes by position as well, but a list of lists would go as `[]`, so an "or" block's groups need their keys. An inverse operator ends in `.inverse`, as `starts_with.inverse`. The server checks the rules against the builder's constraints and limits, and drops the whole tree when a rule names a constraint that the builder lacks or an operator that the constraint doesn't have, or when the tree passes the builder's rules or depth: the list is then unfiltered, and nothing of the tree reaches the database. The Forge's community team picks a sponsor's readers by a segment:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, SubscriberStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_segment_keeps_the_readers_who_match_it(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let ann = create!(Subscriber::factory() { first_name: "Ann", status: SubscriberStatus::Pending }).await?;
    let anh = create!(Subscriber::factory() { first_name: "Anh", locale: "vi" }).await?;
    let andy = create!(Subscriber::factory() { first_name: "Andy" }).await?;

    // Readers whose first name starts with "an", and who are pending or read the Vietnamese edition.
    let segment = json!({
        "0": { "constraint": "first_name", "operator": "starts_with", "value": "an" },
        "1": { "or": {
            "0": { "0": { "constraint": "status", "operator": "is", "value": ["pending"] } },
            "1": { "0": { "constraint": "locale", "operator": "is", "value": ["vi"] } },
        } },
    });
    app.halogen()
        .filter_named("builder", segment)
        .index::<SubscriberResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_can_see_table_records([ann.id, anh.id])
        .assert_can_not_see_table_records([andy.id]);

    // A rule on a column that the builder doesn't list drops the segment, which keeps Andy.
    let unlisted = json!({ "0": { "constraint": "interests", "operator": "contains", "value": "weekly" } });
    app.halogen()
        .filter_named("builder", unlisted)
        .index::<SubscriberResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_can_see_table_records([andy.id]);
    Ok(())
}
```

A constraint whose operators can't compare its column is a compile error rather than a test, as `NumberConstraint::new(Subscriber::email)` is.

## Saved views

A panel with [saved views](panel.md#saved-views) answers the Views menu's requests, which three helpers send from the list, as the menu does:

- `save_view::<R>(choice)` saves the list's query as one of the user's views. The query is the one that `search`, `sort`, `filter`, `filter_named` and `query` build ahead of it, and `choice`, a `SavedViewChoice`, is what the menu's dialog picks: `SavedViewChoice::new("My drafts")`, private and not the default, made the user's default by `as_default()`, shared with the team by `shared()`, and given the layout of the table's columns by `layout(TableLayout { .. })`.
- `update_view::<R>(&id, changes)` changes the user's view whose id is `id`, by what the `halogen::SavedViewChanges` sets: its `name`, the list's `state` that it keeps, whether it is `shared` and whether it `is_default`.
- `delete_view::<R>(&id)` deletes it.

Each answers with a redirect back to the list, which `assert_redirect_back()` checks, and a toast. A view that isn't the user's own answers `404`, whether it is another user's private view or one that the team shares, and so does every request to a list whose table is `without_saved_views()`, while a user whom the list's `view_any` refuses gets `403`. Sharing a view, as it is saved or later, takes the resource's policy's `share_views`, and a user whom it refuses gets `403`. An empty name or one past 255 characters, a query past 8,000 and a layout that isn't one of a table's are a `422`.

On the list's page, `saved_views()` returns the menu's `SavedViews`: the `views` that the user may apply, their own first and then those that the team shares, and `can_share`, whether the policy lets them share theirs. `saved_view(name)` returns one `SavedView`, with its `id`, its `state`, which holds the `query` and the `layout`, and whether it is `shared`, the user's default (`is_default`) and their own (`is_own`). `assert_saved_view_missing(name)` passes when the user may apply no view of that name. Each view's state goes through the table's whitelist as it stands, so a test reads what the view applies today, and a view that names a filter, column, sort or group that the table doesn't have reads without it.

An editor at The Forge shares "This week's tutorials" with the newsroom; another editor applies it and copies it, but can't rename it:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Category, Post, User};
use halogen::SavedViewChanges;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editors_shared_view_applies_for_the_newsroom(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let colleague = User::factory().editor().create().await?;
    let tutorials = create!(Category::factory() { name: "Tutorials" }).await?;

    app.halogen()
        .filter_relationship(Post::category, tutorials.id)
        .query([("group", "stage")])
        .save_view::<PostResource>(SavedViewChoice::new("This week's tutorials").shared())
        .acting_as(&editor)
        .await
        .assert_redirect_back();

    let list = app.halogen().index::<PostResource>().acting_as(&colleague).await.assert_halogen();
    let shared = list.saved_view("This week's tutorials");
    assert!(shared.shared && !shared.is_own);
    assert_eq!(shared.state.query, format!("group=stage&filter%5Bcategory%5D={}", tutorials.id));

    let rename = SavedViewChanges { name: Some("Mine now".to_owned()), ..SavedViewChanges::default() };
    app.halogen()
        .update_view::<PostResource>(&shared.id, rename)
        .acting_as(&colleague)
        .await
        .assert_not_found();
    Ok(())
}
```

A user's default view applies when they visit the list without a query: the list answers with a redirect to the view's query, so the address shows the list it holds. A visit with a query, and the list's own reloads, which send Inertia's `X-Inertia-Partial-Component` header, stay where they are. A moderator who keeps "My spam sweep" as their default is sent from `index::<CommentResource>()` to `/admin/comments?group=&tab=spam`, which `assert_redirect_to` checks.

## Tables from other sources

A table whose rows come from elsewhere than a model, such as the crawl errors that a search engine's API reports, is a `Table` of `#[derive(halogen::Row)]` rows that a `TableSource` fills. Test the source on its own, as a unit:

- `source_problems::<User, S>(owner, &table)` lists what the table claims of the source `S` that the source can't do, a sortable column that its `SORTABLE` doesn't name, a search without `SEARCHABLE` or a filter that its `FILTERABLE` doesn't name, each as the sentence that fails the boot; it is empty when the source keeps every claim;
- `records(&query, &user)` reads a page, for a `SourceQuery` that holds the search, the sort levels, the filters, the page and its size as the table passes them, the sort ending with the row's key.

```rust,no_run,test_harness
use std::collections::BTreeMap;

use app::models::User;
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn, source_problems};
use laravel::testing::prelude::*;
use serde::Serialize;

/// A crawl error that the search engine reports for one of the magazine's URLs.
#[derive(halogen::Row, Serialize, Clone)]
pub struct CrawlError {
    #[row(key)]
    pub url: String,
    pub clicks: i64,
}

/// The search engine's report, which holds its rows in whatever order they arrive.
pub struct Report(Vec<CrawlError>);

impl TableSource<User> for Report {
    type Row = CrawlError;

    const SORTABLE: &'static [&'static str] = &["clicks", "url"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<CrawlError>> {
        let mut rows = self.0.clone();
        for &(field, direction) in query.sort.iter().rev() {
            rows.sort_by(|a, b| {
                let order = match field {
                    "clicks" => a.clicks.cmp(&b.clicks),
                    _ => a.url.cmp(&b.url),
                };
                if direction == SortDirection::Desc { order.reverse() } else { order }
            });
        }
        let total = rows.len() as u64;
        let rows = rows.into_iter().skip(query.offset() as usize).take(query.per_page as usize).collect();
        Ok(SourcePage { rows, total: Some(total) })
    }
}

#[laravel::test]
async fn crawl_errors_that_tie_keep_one_order(_app: Application) -> laravel::Result<()> {
    let table = Table::new()
        .columns((TextColumn::new(CrawlError::url), TextColumn::new(CrawlError::clicks).sortable()))
        .paginated([2]);
    assert!(source_problems::<User, Report>("The Search Console page", &table).is_empty());

    let editor = User::factory().editor().create().await?;
    let report = Report(["/d", "/a", "/c"].map(|url| CrawlError { url: url.into(), clicks: 3 }).to_vec());
    let mut urls = Vec::new();
    for page in [1, 2] {
        let query = SourceQuery {
            search: None,
            sort: vec![("clicks", SortDirection::Desc), ("url", SortDirection::Asc)],
            filters: BTreeMap::new(),
            page,
            per_page: 2,
        };
        urls.extend(report.records(&query, &editor).await?.rows.into_iter().map(|row| row.url));
    }
    assert_eq!(urls, ["/a", "/c", "/d"]);
    Ok(())
}
```

A schema page that shows such a table under its form keeps the table's state in the query string under `table`, as `table[page]=2` (see [A table under the form](panel.md#a-table-under-the-form)), which a visit through `app.get` sends.

## Record stores

A [store-backed resource](resources.md) stands on a `RecordStore`, whose list, finds and writes the panel trusts as it trusts a model's queries: that its pages repeat no record and miss none, that a key outside the user's reach finds nothing, and that a save over a newer version writes nothing. `assert_store_conforms::<S, U>(&app, fixtures)` runs the store `S`, as the application's container holds it, through that contract for one user. `StoreFixtures::new(&user, keys)` says which records the store holds for them, and what else to try:

- `search(term, keys)`, the records that a search finds;
- `sort(field)`, a field that two of the records at least share a value of, by which the store sorts both ways, and by its key where the values tie;
- `outside(key)`, a key that names no record that the user may see, which the store neither lists nor finds;
- `create(data)` and `update(key, data)`, the form's data that the store creates a record from and writes over one.

The assertion reads the store's list over pages of two, in the same order each time, with a total that counts every record when it gives one; finds each record by its key as it lists it; creates a record and finds it, when the store creates; refuses an update with a version that isn't the record's own as `Stored::Stale`, writing nothing, and saves one with the record's version; and deletes what it created or updated. Each step runs as far as the store's `CAPABILITIES`, `SEARCHABLE` and `SORTABLE` say, and a step that the fixtures leave without what it runs on panics, naming it. The first step that the store fails panics too, naming the step. The Forge holds its Media library's store over a faked public disk to the contract:

```rust,no_run,test_harness
use app::models::User;
use app::stores::{MediaFile, MediaStore};
use halogen::form::FormData;
use halogen::testing::{StoreFixtures, assert_store_conforms};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_media_library_keeps_the_store_contract(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    for name in ["hanoi-room.jpg", "hanoi-room-copy.jpg", "saigon-stage.jpg"] {
        public.put(&format!("media/{name}"), "a photo").await?;
    }
    let editor = User::factory().editor().create().await?;
    let mut renamed = FormData::new();
    renamed.set(MediaFile::name, "hanoi-room-wide.jpg");

    let fixtures = StoreFixtures::new(&editor, ["hanoi-room.jpg", "hanoi-room-copy.jpg", "saigon-stage.jpg"])
        .search("HANOI", ["hanoi-room.jpg", "hanoi-room-copy.jpg"])
        .sort(MediaFile::size)
        .outside("../avatars/linh-tran.jpg")
        .update("hanoi-room-copy.jpg", renamed);
    assert_store_conforms::<MediaStore, _>(&app, fixtures).await
}
```

The resource's pages over the store are tested as any resource's, through `index`, `edit`, `update` and `call_action`. Its store reads for a user, so a guest of a panel with [guest access](#guest-access) reaches none of its records. A store that serves a panel with tenants reads the request's tenant with `halogen::tenancy::key`, and [`assert_tenant_isolation`](#tenants) holds it to the tenant as it holds a model's resource.

## Form input

A `FormData::<Post>::new()` is the input that a post's form submits when it creates or updates a post. `set` takes a value of the type that the field writes: for a column, a `bool` for a `bool` column, a `civil::Date` for a date, text for a `String` and for the plaintext behind a `PasswordHash`, a `T` for a JSON column of `T`, and for an `Option` column either a value or `None`, which empties the column. It also takes the key of an [extra input](resources.md#extra-inputs), a field with no column, as `.set(StaffInput::password_confirmation, "secret123")` does on a staff member's form. `set_relationship` gives a `#[belongs_to_many]` relation's field the keys of the very records that the write should link, and no others.

Leave a field out of the input and an update keeps its value, while a create gives it its default. Before validating, the server [trims and strips](fields.md#trimming-and-stripping) a text field's value, `set`'s included, so a title made only of spaces fails `required`.

```rust,standalone_crate
# use app::*;
use halogen::testing::FormData;
use laravel::time::civil;

use crate::models::{Post, Tag};

/// The input of a post's edit that tags it, and clears its reviewer.
pub fn tagged(title: &str, tags: &[Tag]) -> FormData<Post> {
    FormData::<Post>::new()
        .set(Post::title, title)
        .set(Post::excerpt, "What this post is about.")
        .set(Post::published, true)
        .set(Post::expires_on, civil::date(2026, 12, 31))
        .set(Post::reviewer_id, None)
        .set_relationship(Post::tags, tags.iter().map(|tag| tag.id))
}
# fn main() {}
```

With `version`, the input carries the record's version from the moment the edit page opened (see [Stale saves](#stale-saves)). Each request helper knows its resource's model, so a `FormData::new()` passed straight to one needs no type annotation. A schema page's or a record page's form takes a `FormData` of the page's data type in the same way.

`.set(Post::published, "yes")` and a column of some other model are compile errors. To send what the form never would, such as a value that the column rejects or a key that the form lacks, use `store_raw` and `update_raw`, which accept any JSON.

## Writing records

`store` and `update` make the same requests as the panel's forms, with the input, a `FormData`, sent as JSON. Once the create or save succeeds, the redirect follows [After a save](resources.md#after-a-save): the record's edit page, unless the panel or the resource names another. If the user may not update the record that they have just saved, they land on its View page instead when they may view it, and on the list when they may not.

The form's other buttons add a query string to those requests, which you put ahead of the helper with `query`. "Create & create another" is `store` under `query([("_another", 1)])`, which returns to the create page. A [section with its own save](fields.md#layouts) is `update` under `query([("_section", 1)])`: only the section's fields go, and the edit page comes back. `autosave::<R>(key, input)` is the save that the edit page of an [autosaving](resources.md#saving-the-form) resource makes unprompted, which returns to the edit page without a toast.

A delete runs the built-in `DeleteAction` through `call_action` (see [Actions](#actions)) and redirects to the list. A delete sent from the list, as with `.from("/admin/posts?page=2")`, goes back to that list with its search, its filters and its page. A resource that soft-deletes its records puts the record in [the trash](#the-trash) instead.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_author_writes_a_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::title, "Hello"))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Hello", "user_id": author.id })).await;

    let post = create!(Post::factory() { user: &author }).await?;
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Renamed"))
        .acting_as(&author)
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));

    app.halogen()
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    Ok(())
}
```

No `user_id` goes with the create: on create, the server sets the post's author itself (see [Fields](fields.md#who-sees-and-changes-a-field)), which makes the stored post the creator's.

`create_url_with` on a resource builds the address of a create page that opens with [the values you give](resources.md#linking-to-a-resources-pages) already in its fields. Open it with `app.get(&url)`, and find each field's starting value at `form_field(name)["default"]`. At The Forge, a moderator files a comment starting from its post:

```rust,no_run,test_harness
use app::admin::resources::CommentResource;
use app::models::{Comment, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_comment_filed_from_a_post_starts_on_that_post(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let post = create!(Post::factory() { title: "Ownership in practice" }).await?;

    let url = CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))?;
    let page = app.get(&url).acting_as(&moderator).await.assert_halogen();
    assert_eq!(page.form_field("post_id")["default"], json!(post.id));
    page.equals("optionLabels.post_id", "Ownership in practice");
    Ok(())
}
```

### In a simple resource's modal

A [simple resource's](resources.md#simple-resources) modal saves through the same `store` and `update`, and its save goes back to the list, which shows the save's toast, rather than to a page of the record's. The modal's record carries its version at `recordModal.record.version`, which an update sends as an edit page's does, and a save that another overtook comes back with the `conflict` flash (see [Stale saves](#stale-saves)). The record's create and edit pages don't exist, so their URLs answer `404`. The Forge's editors rename a tag from the tags list:

```rust,no_run,test_harness
use app::admin::resources::TagResource;
use app::models::{Tag, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editor_renames_a_tag_in_the_lists_modal(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let rust = create!(Tag::factory() { name: "Rust", handle: "rust" }).await?;
    let list = app.halogen().index_url::<TagResource>();
    assert_eq!(app.halogen().edit_url::<TagResource>(rust.id), format!("/admin/tags?edit={}", rust.id));

    let opened = app
        .halogen()
        .edit::<TagResource>(rust.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .equals("recordModal.record.name", "Rust")
        .prop("recordModal.record.version")
        .cloned()
        .expect("the record's version");

    let renamed = FormData::new().set(Tag::name, "Rust lang").set(Tag::handle, "rustlang");
    app.halogen()
        .update::<TagResource>(rust.id, renamed.version(opened))
        .acting_as(&editor)
        .from(&list)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Tag saved");
    assert_eq!(Tag::find_or_fail(rust.id).await?.handle, "rustlang");

    app.get(format!("/admin/tags/{}/edit", rust.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    Ok(())
}
```

### Editable cells

An [editable column](columns.md#editable-columns), such as The Forge's comment status, a `SelectColumn` in each row of the moderation queue, writes its record one column at a time. `update_column::<R, _>(key, column, value)` makes that write as the cell does: a `PATCH` to `{panel}/{resource}/{key}/columns/{name}` with the value, and the row's version when `versions` gives it, which the list's `recordVersions` prop holds by route key. The column is the model's, as in `update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)`, so a column of another model doesn't compile.

The write is the edit page's save of that one field. It checks the policy's `update`, the field's rules, its `visible_to` and `editable_by`, and the row's version, runs the save's hooks and write events, and goes back with the save's toast:

- a user whom the policy refuses gets `403`, as does one whose table is read-only or whose form is locked on that field;
- a column that the user's table doesn't edit answers `404`;
- a value that the field refuses, or a select column's value that isn't one of its enabled options, answers `422` with the field's error;
- a version that another write overtook writes nothing, and the list comes back with a danger toast, "The comment changed since you opened it."

```rust,no_run,test_harness
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_moderator_approves_a_comment_from_its_row(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let author = User::factory().author().create().await?;
    let comment = Comment::factory().status(CommentStatus::Pending).create().await?;

    let version = app
        .halogen()
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .prop(&format!("recordVersions.{}", comment.id))
        .cloned()
        .expect("the row's version");
    app.halogen()
        .versions([(comment.id, version)])
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Approved)
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Comment saved");
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);

    app.halogen()
        .update_column::<CommentResource, _>(comment.id, Comment::status, CommentStatus::Spam)
        .acting_as(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .update_column::<CommentResource, _>(comment.id, Comment::author_name, "Spammer")
        .acting_as(&moderator)
        .await
        .assert_not_found();
    Ok(())
}
```

## The trash

A resource that [soft-deletes](resources.md#soft-deletes) its records puts a deleted record in the trash, out of its list, and keeps it there for a restore. Its `DeleteAction` sets the record's deletion time and answers as any delete does, and the list leaves the record out until the trash's filter asks for it: `query([("filter[trashed]", "1")])` lists the trash with the other records, and `"0"` the trash alone. A record in the trash offers `RestoreAction`, under the policy's `restore`, and `ForceDeleteAction`, under its `force_delete`, which `call_action` runs and the [record action assertions](#actions-on-the-page) read; a record outside the trash offers neither, and a second delete of a record in the trash answers `403`. The bulk forms, `RestoreBulkAction` and `ForceDeleteBulkAction`, skip each selected record that isn't in the trash, as a bulk run [skips a record](#each-records-outcome) that its action doesn't allow.

A delete's toast offers a Restore to a user whom the policy lets restore the record. `toast_action_url("restore")` reads the URL that it posts to, and the test posts `{}` to it as the toast's button does; `assert_no_toast_action("restore")` checks that the toast doesn't offer it. A delete of several records offers an Undo instead, which `undo_url()` reads (see [Undoing a run](#undoing-a-run)). The Forge's moderators delete comments, and the editors restore the fair ones:

```rust,no_run,test_harness
use app::admin::resources::CommentResource;
use app::models::{Comment, User};
use halogen::Status;
use halogen::action::{DeleteAction, RestoreAction};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editor_restores_a_fair_comment(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let editor = User::factory().editor().create().await?;
    let spam = Comment::factory().create().await?;
    let fair = Comment::factory().create().await?;

    app.halogen()
        .call_action::<CommentResource, DeleteAction>(spam.id, ())
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Deleted.")
        .assert_no_toast_action("restore");
    app.halogen()
        .query([("filter[trashed]", "0")])
        .index::<CommentResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([spam.id])
        .assert_record_action_visible::<RestoreAction>(spam.id);

    let restore = app
        .halogen()
        .call_action::<CommentResource, DeleteAction>(fair.id, ())
        .acting_as(&editor)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .toast_action_url("restore");
    app.post(&restore)
        .acting_as(&editor)
        .json(json!({}))
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Restored.");
    assert_eq!(Comment::find_or_fail(fair.id).await?.deleted_at, None);
    Ok(())
}
```

A restore dispatches `RecordUpdated`, and a permanent delete `RecordDeleted` (see [Write events](#write-events)).

## Uploads

A [file field](fields.md#uploads) uploads each file on its own, before the form is sent, to `POST {panel}/uploads`, and the form then submits the upload's token in the file's place. A test makes the same two requests. The upload is a multipart form, sent with the framework's `form` and `attach`, that names the page's resource in `resource` and the field in `field`, and on an edit page the record in `record`. The field is named by its path in the form: `cover` for a post's cover, `speakers.headshot` for the headshot in each item of a meetup's speakers, and `sections.sponsor.logo` for the logo in an issue's sponsor blocks, the block's type standing between the list and its field. The answer is JSON with the `token`.

The token is good for a day, in the session that uploaded it, so the save carries the upload's cookies with `with_cookies_from(&uploaded)`. The save then puts the token where the file goes: `FormData::set(Post::cover, &token)` for a field of the form, or the item's own field, as a speaker's `headshot`, for a field inside a repeater's items or a builder's blocks. A token that another field uploaded, or a path that the record doesn't hold, is a validation error on the field's own path, as `speakers.1.headshot`, and fills nothing. The framework's `storage::fake(disk)` keeps the stored files in memory, where `assert_exists` finds them, and the edit page previews each stored file from `fileUrls`, keyed by the field's path and then by the file's path.

The upload is refused before anything is kept: `401` without a login, `404` for a field that isn't a file field of the page and for a `record` outside the resource's query scope, `403` for a user who may not create the resource's records or, with `record`, update that record, and `422` on `file` for a file that breaks the field's [rules](fields.md#the-rules-of-each-file). The Forge's organisers add each guest speaker's headshot to the meetup's running order:

```rust,no_run,test_harness
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Speaker, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn a_speakers_headshot_uploads_inside_its_item(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    let organiser = User::factory().moderator().create().await?;

    let uploaded = app
        .post("/admin/uploads")
        .acting_as(&organiser)
        .header("accept", "application/json")
        .form([("resource", "meetups"), ("field", "speakers.headshot")])
        .attach("file", Attachment::fake_image("linh.png", 64, 64))
        .await;
    uploaded.assert_ok();
    let token = uploaded.json()["token"].as_str().expect("the upload's token").to_owned();

    let linh = Speaker {
        name: "Linh".into(),
        topic: "Async Rust".into(),
        minutes: 30,
        email: None,
        keynote: false,
        github: None,
        headshot: Some(token),
    };
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust Hanoi")
                .set(Meetup::starts_at, "2027-03-04T11:00:00Z".parse::<Timestamp>()?)
                .set(Meetup::ends_at, Some("2027-03-04T14:00:00Z".parse::<Timestamp>()?))
                .set(Meetup::speakers, Json(vec![linh])),
        )
        .acting_as(&organiser)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");

    let meetup = Meetup::first_where(Meetup::title.eq("Rust Hanoi")).await?.expect("the meetup");
    let headshot = meetup.speakers.0[0].headshot.clone().expect("Linh's headshot");
    assert!(headshot.starts_with("speakers/"), "{headshot}");
    public.assert_exists(&headshot).await;
    Ok(())
}
```

A repeater's items and a builder's blocks are validated one by one, so the errors of a save name the item, as `speakers.3.github` for the fourth speaker's GitHub account, and a save with more items than the field [processes](fields.md#lists-and-blocks) answers `413`.

## Validation errors

Sent as JSON, invalid input gets `422` and the errors. The panel's forms don't send JSON, though: they submit through Inertia, which turns a validation error into a redirect back to the form with an error bag. `submitted_from(page)` submits the same way, with the panel's form headers, as though from `page`. The errors then show on the page that the redirect leads to, where `assert_has_form_errors`, once `resource` has typed the page, names them by model column:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_needs_a_title(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::title, ""))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    app.halogen()
        .store_raw::<PostResource>(json!({ "title": "Typed", "published": "yes" }))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["published"]);

    let rejected = app
        .halogen()
        .store::<PostResource>(FormData::new().set(Post::title, ""))
        .acting_as(&author)
        .submitted_from("/admin/posts/create")
        .await;
    rejected.assert_redirect_back_with_errors(&["title"]);

    app.halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .with_cookies_from(&rejected)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_has_form_errors([Post::title])
        .assert_not_notified();
    Ok(())
}
```

After a write that succeeds, `assert_has_no_form_errors()` checks that the page it leads to is free of errors.

## Notifications and denied writes

Notifications from a write are flashed, then shown as toasts on the page the write redirects to. A single request can send more than one, a hook's next to the save's for instance, and each shows, in sending order. A resource page's create or save names its model, "Post created" or "Post saved", puts the record's title in the body and adds a View action if the user may view the record, unless the resource gives its own through [`created_notification` or `saved_notification`](resources.md#after-a-save). A delete reports "Deleted.", a relation manager's modal "Created." or "Saved.", and a write that the policy refuses carries the policy's message.

`assert_notified(status, title)` passes when some toast on the page has that status and title, whatever its body and actions say. `assert_notification(notification)` compares one toast in full, written as a `halogen::Notification` with its status, title, body, icon and actions; a link in it to one of the panel's pages is absolute, as `laravel::url::to` makes it. `assert_not_notified()` passes when the page shows no toast at all, as after a form that came back with errors, or after an autosave.

Since The Forge's community team adds readers in a row, creating a subscriber returns to the list, and the toast there links to the reader just added:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, User};
use halogen::testing::prelude::*;
use halogen::{Notification, NotificationAction, Status};
use laravel::testing::prelude::*;
use laravel::url;

#[laravel::test]
async fn a_reader_added_by_the_team_opens_from_the_toast(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;

    let list = app
        .halogen()
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "mai.pham@example.com")
                .set(Subscriber::first_name, "Mai"),
        )
        .acting_as(&moderator)
        .follow_redirects()
        .await;

    let mai = Subscriber::first_where(Subscriber::email.eq("mai.pham@example.com"))
        .await?
        .expect("created");
    list.assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Subscriber created")
                .status(Status::Success)
                .body("mai.pham@example.com")
                .actions([NotificationAction::new("View").url(url::to(&app.halogen().show_url::<SubscriberResource>(mai.id)))]),
        );
    Ok(())
}
```

The panel sends a refused write back to the page it came from, not to an error page, so the request needs its `from`. Follow the redirect to assert on the toast, or, to assert on both the redirect and the toast, send a second request that carries the first one's cookies:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn viewers_change_no_post(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let theirs = create!(Post::factory() { title: "Theirs" }).await?;

    app.halogen()
        .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
        .acting_as(&viewer)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");

    let denied = app
        .halogen()
        .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
        .acting_as(&viewer)
        .from("/admin/posts")
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.halogen()
        .index::<PostResource>()
        .acting_as(&viewer)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");
    Ok(())
}
```

The Forge's viewers can't write anything. When the resource's `query` scope leaves a record out, the answer is `404` rather than a refusal, as an author finds with a post by another writer. Saving a record whose [form is locked](resources.md#locking-the-form) writes nothing as well: the answer is `409` with the reason for the lock, and a request `from` the edit page returns there with that reason in a danger toast.

## Stale saves

The edit page carries the record's [version](resources.md#stale-saves) in `record.version`, and `FormData::version` sends it back with the save. If the record has changed since that version, the update writes nothing and returns with a `conflict` flash, which holds the record's current values:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_stale_save_conflicts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Mine" }).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);

    let opened = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the record's version");
    post.clone().update().title("Theirs").await?;

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Mine").version(opened))
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.title", "Theirs");
    Ok(())
}
```

The save of a section and an autosave also carry the version, and run into the same conflict, minus the toast. A [simple resource's](#in-a-simple-resources-modal) modal sends the version that `recordModal.record.version` holds and goes back to the list with the same flash, and an [editable cell](#editable-cells) sends its row's version from `recordVersions`, whose conflict writes nothing and shows a danger toast instead.

## Live fields

`form_state::<R>(input)` changes one [live field](fields.md#live-fields) of the resource's form the way the browser does. `input`, a `FormData` of the model, holds the form's state before the change; `set(column, value)` then changes that column's field, and so chooses which `after_state_updated` runs. Without `record(key)`, the state is the create page's; with it, the edit page's for that record. The change passes the same authorization as the page's save, and writes nothing.

The awaited change is a `FormStateResponse`. With `assert_set(column, value)` you check a value that the hook wrote, with `assert_not_set(column)` that the hook kept the user's value, and `patch()` hands back the whole of the hook's change: the values it wrote and, per field that it touched, the options or whether the field is hidden, required or disabled. Since the response dereferences to the framework's `TestResponse`, a refusal is checked as with any response:

- `403` when the user may not change the field, or the policy doesn't let them save the form;
- `404` for a field that the page doesn't show or that has no `after_state_updated`, and for a record that the resource's query scope leaves out.

A user's live field changes share one rate limit with the form's live validation.

```rust,no_run,test_harness
use app::admin::resources::MeetupResource;
use app::models::{Meetup, User, Venue};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn choosing_a_venue_fills_the_capacity(app: Application) -> laravel::Result<()> {
    let organiser = User::factory().moderator().create().await?;
    let hall = create!(Venue::factory() { capacity: 120 }).await?;

    app.halogen()
        .form_state::<MeetupResource>(FormData::new().set(Meetup::title, "Rust Hanoi"))
        .set(Meetup::venue_id, hall.id)
        .acting_as(&organiser)
        .await
        .assert_set(Meetup::capacity, 120)
        .assert_not_set(Meetup::title);
    assert_eq!(Meetup::query().count().await?, 0, "a live change writes nothing");

    let author = User::factory().author().create().await?;
    app.halogen()
        .form_state::<MeetupResource>(FormData::new())
        .set(Meetup::venue_id, hall.id)
        .acting_as(&author)
        .await
        .assert_forbidden();
    Ok(())
}
```

## Relationship select options

A relationship select fetches its options from the server as the user types. `options::<R>(field)` makes that fetch for the select on `field`, searching with the panel's `search`, and gets back a JSON list of pairs of `value` and `label`. On an edit page, `query([("record", key)])` tells the server which record is open, so that a select which ignores the record can leave it out. A select that depends on other fields' values sends them along: `query([("parent", 3)])` for a single parent, or one `parent[]` pair per parent, in order, for several. The answer is `403` for a field that `visible_to` withholds and for a relationship select that the user may not change, and `404` for a field that loads no options.

`filter_options::<R>(filter)` does the same for a relationship filter. With `query([("values[]", key)])`, it fetches the options of the keys given instead, as the list does to label the chips of its active filters. A relationship select among a dashboard's filters loads its options from the dashboard itself, through `page_options::<P>(field)`, as [Dashboards](#dashboards) shows.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_reviewer_is_found_by_email(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let ann = create!(User::factory() { name: "Ann", email: "ann@theforge.example", role: Role::Editor }).await?;

    let options = app
        .halogen()
        .search("ann@theforge")
        .options::<PostResource>("reviewer_id")
        .acting_as(&editor)
        .await
        .json();
    assert_eq!(options, json!([{ "value": ann.id.to_string(), "label": "Ann (ann@theforge.example)" }]));
    Ok(())
}
```

### Option forms

A relationship select that has [`create_option_form()` or `edit_option_form()`](fields.md#creating-and-editing-the-related-record-in-place) shows the related resource's form in a modal. Four helpers send that modal's requests just as the browser does, and each names the page's resource `R` and the select's field:

- `option_form::<R>(field)` gets the create form, which the modal asks for on opening;
- `create_option::<R, N>(field, input)` saves a related record from it, `input` being a `FormData` of the related model `N`;
- `edit_option_form::<R>(field, key)` loads the edit form of the chosen record, `key` being its key as the select holds it;
- `update_option::<R, N>(field, key, input)` submits that form for the chosen record.

Both forms arrive as JSON, with a `heading`, such as "Create venue" or "Edit venue", the related resource's slug in `resource` and its URL in `resourceUrl`, and the `form` itself. The edit form also holds the `record`, minus the values of fields hidden from the user, its route key in `recordKey`, the `optionLabels` of the record's own relationship choices, and the `fileUrls` of its files. Saving goes through the related resource's write path, with its policy, validation and hooks, then back to the sending page, which receives the saved record's option in the `option` flash: the `value`, and the `label` as the select shows it.

The create and edit pages tell the browser which buttons the user gets: the select's `form_field(name)["createOptionForm"]` and `["editOptionForm"]` are `true` when the related resource allows them, and absent when it doesn't. The requests are refused as the buttons are:

- all four answer `403` when the user may not see or change the select, when the select lacks that form, or when the related resource's policy refuses it: `view_any` and `create` for the create form, `view_any` for the edit form;
- `edit_option_form` answers `403` when the policy doesn't let the user `update` the chosen record, and that record's save goes back with the policy's message as a danger toast, like any [refused write](#notifications-and-denied-writes);
- a key that matches no record within the related resource's query scope answers `404`;
- invalid input gets the errors that the related resource's own create or save would give it (see [Validation errors](#validation-errors)).

While scheduling a meetup, The Forge's moderators book its venue from the select, and later fix the venue's city from that same select:

```rust,no_run,test_harness
use app::admin::resources::MeetupResource;
use app::models::{User, Venue};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_venue_is_booked_from_the_meetup(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let venue = |city: &str| {
        FormData::<Venue>::new()
            .set(Venue::name, "Toong Hoan Kiem")
            .set(Venue::capacity, 80)
            .set(Venue::address, "12 Ly Thai To")
            .set(Venue::city, city)
            .set(Venue::country_code, "VN")
    };

    let modal = app
        .halogen()
        .option_form::<MeetupResource>("venue_id")
        .acting_as(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["resource"], "venues");

    app.halogen()
        .create_option::<MeetupResource, Venue>("venue_id", venue("Ha Noi"))
        .acting_as(&moderator)
        .from("/admin/meetups/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.label", "Toong Hoan Kiem (Ha Noi)");
    let booked = Venue::first_where(Venue::name.eq("Toong Hoan Kiem")).await?.expect("the venue");

    let modal = app
        .halogen()
        .edit_option_form::<MeetupResource>("venue_id", booked.id)
        .acting_as(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(modal["heading"], "Edit venue");

    app.halogen()
        .update_option::<MeetupResource, Venue>("venue_id", booked.id, venue("Hanoi"))
        .acting_as(&moderator)
        .from("/admin/meetups/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("option.value", booked.id.to_string())
        .flash("option.label", "Toong Hoan Kiem (Hanoi)");
    Ok(())
}
```

## Actions

`call_action::<R, A>(key, input)` does what the trigger of `A`, a record action of the resource `R`, does: it runs `A` on the record with the route key `key`, with the input that the action's modal collects. `EditAction`, `ViewAction`, `DeleteAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction` and `ImpersonateAction` are built in and run the same way. When the record doesn't offer the action, because the action's `visible` closure or its policy hides it there, the answer is `403`, as no page of the panel would make that request. Naming an action of another resource, or one of another kind, is a compile error. An action that [requires a password confirmation](#password-confirmation) runs only with `with_password_confirmed`.

Each of the other kinds of action has a helper that matches its trigger:

- `call_resource_action::<R, A>(input)`, for a [resource action](actions.md#resource-actions), which has no record and sits in the list's header or toolbar;
- `call_bulk_action::<R, A>(keys, input)`, for a bulk action on the records with the given route keys, as from the selection bar;
- `call_bulk_action_on_matching::<R, A>(input)`, for one on every record that the panel's `search` and filters match, as after "select all", and `call_bulk_action_on_matching_except::<R, A>(except, input)`, for one on every match but the records whose route keys are in `except`, as after "select all" and then deselecting some rows;
- `call_bulk_collection_action::<R, A>(keys, input)`, for a [collection action](actions.md#collection-actions), which runs a single time on the whole selection;
- `call_page_action::<P, A>(input)`, for a [page action](actions.md#page-actions) in the header of a [schema page](#schema-pages), a [custom page](#custom-pages) or a [dashboard](#dashboards).

A bulk run rejects each record that the action doesn't allow, and its toast sums up [each record's outcome](actions.md#each-records-outcome), with the records that the run didn't write listed by reason in its body:

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_publish_and_delete_drafts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let draft = create!(Post::factory() { user: &editor }).await?;
    let published = create!(Post::factory().published() { user: &editor }).await?;

    app.halogen()
        .call_action::<PostResource, Publish>(draft.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published.");

    app.halogen()
        .call_action::<PostResource, DeleteAction>(published.id, ())
        .acting_as(&editor)
        .await
        .assert_forbidden();

    let other = create!(Post::factory() { user: &editor }).await?;
    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>([other.id, published.id], ())
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.");

    app.halogen()
        .filter(Post::stage, Stage::Draft)
        .call_bulk_action_on_matching::<PostResource, DeleteBulkAction>(())
        .acting_as(&editor)
        .from("/admin/posts")
        .await
        .assert_redirect();
    Ok(())
}
```

Syncing the partner feed, from the posts list, is up to The Forge's editors, while its community team emails a selection of readers all at once:

```rust,no_run,test_harness
use app::admin::actions::{EmailSelectedSubscribers, EmailSubscribersInput, SyncPartnerFeed};
use app::admin::resources::{PostResource, SubscriberResource};
use app::models::{Subscriber, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_leave_the_partner_feed_to_the_editors(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<SyncPartnerFeed>();
    app.halogen()
        .call_resource_action::<PostResource, SyncPartnerFeed>(())
        .acting_as(&author)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_selected_readers_share_one_email(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let ann = Subscriber::factory().create().await?;
    let bao = Subscriber::factory().create().await?;
    let mail = mail::fake();

    app.halogen()
        .call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>(
            [ann.id, bao.id],
            EmailSubscribersInput {
                subject: "Your issue was delayed".into(),
                message: "The issue goes out on Monday.".into(),
            },
        )
        .acting_as(&moderator)
        .from("/admin/subscribers")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Emailed 2 readers.").status(Status::Success));
    mail.assert_queued_times::<Message>(1);
    Ok(())
}
```

With the framework's Precognition headers, `precognition: true` and a `precognition-validate-only` that lists the fields to check, a run only validates, as a modal's step or footer action does before it goes on. Nothing runs: valid input answers `204`, and invalid input `422` with the fields' errors.

### In several panels

An action that several [panels](actions.md#several-panels) show is written once, and one test runs it in each. `call_action::<R, A>(..)` runs it in the panel `Admin`, and `app.halogen().panel::<Write>().call_action::<R2, A>(..)` in the panel `Write`, where `R2` may be the same resource or the one that the panel lists the model through, so the test asserts on its outcome in each, under each panel's access rule. The Forge's writers send a draft to review from the Posts list in `/admin`, and its contributors from a draft's edit page in `/write`: `call_action::<PostResource, SubmitForReview>(post.id, ())` and `panel::<Write>().call_action::<DraftResource, SubmitForReview>(draft.id, ())` run the same type, whose policy refuses a post that is already in review in both.

A panel that doesn't list the action has no run of it: a run posted there answers `404`, as for an action that the place doesn't have, and so does an action that a shared resource or page adds with [`in_panel`](actions.md#a-resource-or-a-page-that-several-panels-share) for another panel. The page of each panel shows the actions that its places list, which `assert_record_action_visible`, `assert_header_action_visible` and `assert_page_action_visible` read there. A test of an action whose handler differs by panel through `halogen::is_panel::<Write>()` runs it in each panel and asserts on each outcome, and the [activity log](activity-log.md#testing) assertions read the log of the panel that the test's requests go to.

### Each record's outcome

After a bulk run, the flash of the page it redirects to records the run's result for every selected record. `assert_outcome(key, outcome)` checks a single record against `Outcome::Succeeded`, `Rejected`, `Failed` or `NotAttempted`, all from the prelude. `bulk_outcome()` gives back the outcomes of the whole selection, in selection order, each with the record's title and the reason, and panics if no bulk run led to the page. `assert_partial()` checks for a run that did only part of its work, which its warning toast reports: a bulk run that wrote some of its records and not others, or any run that returned [`ActionResult::partial`](actions.md#partial-work-and-data).

### The record as the user saw it

An action that [requires the version](actions.md#the-record-as-the-user-saw-it) can only check one that the run sends. `versions([(post.id, version)])` supplies the versions that the page showed, keyed by route key, and then a record action's run sends its record's version, and a bulk action's run the versions of the selected records. The page shows a version as `version` in the row's action state, or as `record.version` on the edit page. When an editor at The Forge publishes a post that its writer has changed meanwhile, nothing is written:

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput, PublishSelected};
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_publish_what_they_reviewed(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory().stage(Stage::Ready) { user: &editor, title: "Reviewed" }).await?;
    let list = app.halogen().index::<PostResource>().acting_as(&editor).await;
    let reviewed = list
        .assert_halogen()
        .prop(&format!("recordActions.{}.publish.version", post.id))
        .cloned()
        .unwrap_or_default();
    Post::find_or_fail(post.id).await?.update().lock_version(1).await?;

    app.halogen()
        .versions([(post.id, reviewed.clone())])
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The post changed since you opened it.");

    app.halogen()
        .versions([(post.id, reviewed)])
        .call_bulk_action::<PostResource, PublishSelected>([post.id], ())
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_outcome(post.id, Outcome::Rejected);
    Ok(())
}
```

### Halted runs

Two things halt an action: `handle` failing with a client error, such as `laravel::abort_with(409, "..")`, which rolls back its writes as well, and `handle` returning `ActionResult::danger`. Going over the action's rate limit halts it too, with `429`. The user is back on the page with a danger toast, the modal still open and holding their input. On the page that the run redirects to, `assert_action_halted()`, which is Filament's `assertActionHalted`, checks for this. Giving a post at The Forge to the writer who already has it halts:

```rust,no_run,test_harness
use app::admin::actions::{ChangeAuthor, ChangeAuthorInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_stays_with_its_writer(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let author = create!(User::factory().author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.halogen()
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_action_halted()
        .assert_notified(Status::Danger, "An Pham already writes this post.");
    Ok(())
}
```

### Redirects and downloads

When a result [leaves the page](actions.md#leaving-the-page) through `redirect`, the run answers with a redirect that `assert_redirect_to` checks; `ReplicateAction` leads to the copy's edit page. When it leaves with a full page load, as `redirect_external` does, an Inertia request, one sent with the `x-inertia: true` header, gets `409` with the target in `x-inertia-location`, as `ImpersonateAction`'s run does with its link (see [Impersonation](#impersonation)).

A [download](actions.md#downloads) needs two requests, in a test as in the browser. To an Inertia request, the run answers `409` with a signed link in `x-inertia-location`. A single `app.get(link)` then runs the action and answers with the file, which the framework's `assert_download` checks; a second visit finds nothing. The Forge's moderators copy a monthly meetup into the next month, and its admins download what a freelance writer is owed:

```rust,no_run,test_harness
use app::admin::actions::DownloadFeeStatement;
use app::admin::resources::{MeetupResource, StaffResource};
use app::models::{Meetup, User};
use halogen::action::ReplicateAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_meetup_is_copied_to_the_next_month(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let march = create!(Meetup::factory() { title: "Rust Hanoi monthly" }).await?;

    let copied = app
        .halogen()
        .call_action::<MeetupResource, ReplicateAction>(march.id, ())
        .acting_as(&moderator)
        .await;
    let april = Meetup::first_where(Meetup::id.ne(march.id)).await?.expect("the copy");
    copied.assert_redirect_to(app.halogen().edit_url::<MeetupResource>(april.id));
    assert_eq!(april.title, "Rust Hanoi monthly");
    Ok(())
}

#[laravel::test]
async fn an_admin_downloads_a_fee_statement_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = create!(User::factory().contributor() { name: "Freelancer" }).await?;

    let started = app
        .halogen()
        .call_action::<StaffResource, DownloadFeeStatement>(writer.id, ())
        .acting_as(&admin)
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();

    app.get(link.as_str())
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download("Freelancer fee statement.csv");
    app.get(link.as_str()).acting_as(&admin).await.assert_not_found();
    Ok(())
}
```

### Undoing a run

The toast of an [undoable](actions.md#undoing-a-run) run offers an Undo, and `undo_url()` reads the URL that it posts to from the page that the run leads to, or panics when no toast offers one. Post to it as the user who ran the action, and assert on the toast of the page that it goes back to. The undo writes back each record's earlier values where its version still matches, keeps the records that changed since and reports them in its toast, and dispatches `RecordUpdated` for what it writes. The run's write events must reach the panel's listener for the run to offer an undo, so a test that fakes the events starts the fake after the run, as this one does to count the undo's `RecordUpdated`:

```rust,no_run,test_harness
use app::admin::actions::{ApproveSelected, MarkAsSpam};
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, User};
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_undo_keeps_a_comment_changed_since(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let colleague = User::factory().editor().create().await?;
    let kept = Comment::factory().status(CommentStatus::Pending).create().await?;
    let undone = Comment::factory().status(CommentStatus::Pending).create().await?;

    let undo = app
        .halogen()
        .call_bulk_action::<CommentResource, ApproveSelected>([kept.id, undone.id], ())
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    app.halogen()
        .call_action::<CommentResource, MarkAsSpam>(kept.id, ())
        .acting_as(&colleague)
        .await
        .assert_redirect();

    let events = event::fake();
    app.post(&undo)
        .acting_as(&moderator)
        .from("/admin/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(
            Notification::new("Undone.")
                .status(Status::Warning)
                .body("1 comment changed since and was kept."),
        );
    assert_eq!(Comment::find_or_fail(undone.id).await?.status, CommentStatus::Pending);
    events.assert_dispatched_times::<RecordUpdated>(1);
    app.post(&undo).acting_as(&moderator).await.assert_not_found();
    Ok(())
}
```

An undo works once, for the user who ran the action, until its toast closes or it expires. A second post answers `404`, and so do another user's post, a post after `app.delete(&undo)`, which is what a toast that closes without its Undo sends, and a post after ten minutes, which the framework's `travel` reaches.

A run [undone with another action](actions.md#undoing-with-another-action), such as a soft-deleting resource's delete, offers that action under its toast by the action's name, as [The trash](#the-trash) shows: `toast_action_url("restore")` reads the URL that it posts to, which a test posts `{}` to as the toast's button does, and `assert_no_toast_action("restore")` asserts that the toast doesn't offer it, as to a user whom the policy refuses a restore. A bulk delete's Restore is an undo, which `undo_url()` reads.

### Opening an action from a link

A resource's `action_url::<A>(&key)` addresses the list that [opens the action's modal](actions.md#linking-to-an-action) on one record. Visit it, reload the `actionModal` prop as the modal does when it opens, and assert on what the modal shows; a user whom the action refuses gets no modal:

```rust,no_run,test_harness
use app::admin::actions::Approve;
use app::admin::resources::CommentResource;
use app::models::{Comment, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_link_opens_approve_on_the_comment(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let comment = Comment::factory().create().await?;

    app.get(&CommentResource::action_url::<Approve>(&comment.id)?)
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .reload_only(&["actionModal"])
        .await
        .equals("actionModal.heading", format!("Approve {}'s comment?", comment.author_name));
    Ok(())
}
```

## Queued actions

A [queued action](actions.md#queued-actions) dispatches a queue batch, which the framework's queue fake holds without running. `QueueAssertions` checks it: `assert_action_queued::<UnsubscribeSelected>()` that a run of the action was queued, and `assert_bulk_batch(n)` that it was queued in `n` jobs, one for each chunk of at most 100 selected records, and one for a record action or a bulk collection action. `queue.queued_run::<SubscriberResource, _>()` hands back the run's jobs and its batch callback, which the framework's `app.job(job)` and `app.callback(finished).finally()` run as a worker would, so a test can change the records or the user's access between them and assert that a job authorizes each record again. The jobs run in the panel of the request that queued them, whose resources and access rule they read again. Without the queue fake, the tests' `sync` queue runs the jobs and the callback during the request, and a test asserts on the records and the notification instead.

## Form actions

`call_form_action::<R, A>(input)` triggers `A`, a [form action](actions.md#form-actions) on the resource's form, with `input`, a `FormData` of the model, as the form's state. That state is the create page's unless `record(key)` makes it the edit page's for that record. Authorization follows the page's save first and the action's place on the page second, and the run leaves the form unwritten. For a schema page's form, `call_page_form_action::<P, A>(input)` does the same with a `FormData` of the page's data. An action that belongs to another model's form is a compile error.

Like a live field's change, the awaited run is a `FormStateResponse`: `assert_set(column, value)` for a value that the action wrote, `assert_not_set(column)` for a field that it didn't touch, and `patch()` for all of its change. The framework's `TestResponse` underneath gives `assert_json_path`, which finds the action's toast under `notification` and its redirect under `redirect`, and a refusal is checked as with any response:

- `404` for a record that the resource's query scope leaves out, and for an action that the page doesn't show the user, such as one on a field that `visible_to` keeps from them;
- `403` when the action's `authorize`, `visible` or `disabled` refuses the user, or the policy doesn't let them save the form;
- whatever status and errors a client error from `handle` carries, such as `422`;
- `429` once the user goes past the action's `rate_limit`.

When an action calls a service through `laravel::http::client`, the framework's `client::fake()` stands in for the service: it answers in its place and records every request:

```rust,no_run,test_harness
use app::admin::actions::{LocateOnMap, RegenerateApiToken};
use app::admin::resources::{StaffResource, VenueResource};
use app::models::{User, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn an_admin_regenerates_a_writers_token(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = create!(User::factory().author() { api_token: "tok_old" }).await?;

    let response = app
        .halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new().set(User::api_token, "tok_old"))
        .record(writer.id)
        .acting_as(&admin)
        .await;
    response.assert_ok();
    assert_eq!(response.patch().state["api_token"].as_str().map(str::len), Some(40));
    assert_eq!(
        User::find_or_fail(writer.id).await?.api_token.as_deref(),
        Some("tok_old"),
        "the save writes the token that the action generated"
    );

    let editor = User::factory().editor().create().await?;
    app.halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
        .record(writer.id)
        .acting_as(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn locate_on_map_pins_the_address(app: Application) -> laravel::Result<()> {
    let organiser = User::factory().moderator().create().await?;
    let http = client::fake().with(
        "nominatim.openstreetmap.org/*",
        json!([{ "lat": "21.0245", "lon": "105.8532" }]),
    );

    app.halogen()
        .call_form_action::<VenueResource, LocateOnMap>(
            FormData::new()
                .set(Venue::address, "12 Hang Bai")
                .set(Venue::city, "Hanoi"),
        )
        .acting_as(&organiser)
        .await
        .assert_set(Venue::location, Some(Json(json!({ "lat": 21.0245, "lng": 105.8532 }))));
    http.assert_sent(|request| request.url().contains("city=Hanoi"));
    Ok(())
}
```

## Relation managers

For the owner record with the route key `key`, `relation_manager::<StaffResource, PostsRelationManager>(key)` gives a `TestRelationManager`, through which requests reach one of its [relation managers](resources.md#relation-managers). It is typed by the manager: a manager of some other model's relation, or an action that this manager lacks, is a compile error.

**The page.** `page()` opens the page that shows the manager, so the manager's table comes with the page, in the prop that `prop()` names, and `page_url()` gives that page's URL. The page is the owner's edit page with the manager's tab chosen, or the manager's own [relation page](#relation-pages) when the owner's sub-navigation lists one. `reload(version)` requests that prop by itself, as a tab does the first time it shows, with the panel's asset version read from a page's `page().version`. `search`, `sort`, `filter` and `query` set the table's state under the relation's name, as `posts[search]`, and `sort` and `filter` take the related model's columns, as `sort(Post::title, SortDirection::Asc)`.

The badges on the tabs arrive after the page, in the deferred prop `relationManagerBadges`, keyed by the relation of each manager. `missing` confirms that the first response lacks it, and the framework's `deferred("default", &["relationManagerBadges"]).load_deferred_props()` loads it the way the browser does. When a manager's `is_visible` hides it for the owner, there is no tab, and every request to the manager answers `404`.

**Requests.** A form's input is a `FormData` of the related model, and an action's is what its modal collects:

- `store(input)` adds a related record through the create modal's request;
- `edit(key)` loads the record of the edit modal as JSON and `update(key, input)` saves it, while `view(key)` loads the record that `ViewAction`'s modal shows;
- `call_action::<A>(key, input)` triggers a row action for one related record, either a built-in like `DetachAction` or one that the application defines, like `Publish`;
- `call_bulk_action::<A>(keys, input)` triggers a toolbar action such as `DetachBulkAction` for a selection of related records;
- `link::<A>(keys)` links records through `AttachAction` or `AssociateAction`, and `linkable::<A>(search)` returns the picker's offer, bounded by its `search_columns` and `options_scope`;
- `options(field, search)` returns what a relationship select of the manager's form offers.

**Authorization.** Every request checks the owner record as its page would: `view` as the View page does, and the others as the edit page does, so a write by a user who may not update the owner answers `403`. A related record that isn't among the manager's records answers `404`, and an action that the record doesn't offer, or that the View page doesn't show, `403`.

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput};
use app::admin::relation_managers::{PostsRelationManager, TagsRelationManager};
use app::admin::resources::{PostResource, StaffResource};
use app::models::{Post, Tag, User};
use halogen::Status;
use halogen::action::{AttachAction, DetachBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editor_manages_a_writers_posts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let writer = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &writer, title: "A draft" }).await?;

    let posts = app.halogen().relation_manager::<StaffResource, PostsRelationManager>(writer.id);
    let page = posts.clone().search("draft").page().acting_as(&editor).await.assert_halogen();
    page.equals(&format!("{}.query.search", posts.prop()), "draft");

    posts.store(FormData::new().set(Post::title, "Hello")).acting_as(&editor).await.assert_redirect();
    posts
        .call_action::<Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .from(&posts.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published.");

    let rust = create!(Tag::factory() { name: "Rust" }).await?;
    let mine = create!(Post::factory() { user: &editor }).await?;
    let tags = app.halogen().relation_manager::<PostResource, TagsRelationManager>(mine.id);
    tags.link::<AttachAction>([rust.id]).acting_as(&editor).await.assert_redirect();
    tags.call_bulk_action::<DetachBulkAction>([rust.id], ())
        .acting_as(&editor)
        .await
        .assert_redirect();
    Ok(())
}
```

### Relation pages

A manager that the owner's resource registers as a [relation page](resources.md#relation-pages) shows on a page of its own beside the owner's View and edit pages, `Halogen/Resources/Related`, at `{panel}/{resource}/{key}/{relation}`, which the owner's sub-navigation lists. `relation_manager` finds it there by itself: `page()` opens the relation page, `page_url()` gives its URL, `reload` reloads it, and the requests reach the manager as they would in a tab. A relation page needs the owner's View alone, so a user who may view the record and not edit it works there under the related policy, which authorizes each write as it does in a tab. A user whom the owner's View refuses gets `403`, however the page is reached.

The Forge's moderators work through one post's thread on its Comments page:

```rust,no_run,test_harness
use app::admin::actions::Approve;
use app::admin::relation_managers::CommentsRelationManager;
use app::admin::resources::PostResource;
use app::models::{Comment, CommentStatus, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_moderator_approves_a_comment_on_its_posts_page(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let post = Post::factory().create().await?;
    let comment = create!(Comment::factory() { post: &post }).await?;
    let elsewhere = Comment::factory().create().await?;

    let comments = app.halogen().relation_manager::<PostResource, CommentsRelationManager>(post.id);
    assert_eq!(comments.page_url(), format!("/admin/posts/{}/comments", post.id));
    comments
        .page()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Related")
        .equals("relation.name", "comments")
        .has(&format!("{}.recordActions.{}.approve", comments.prop(), comment.id));

    comments
        .call_action::<Approve>(comment.id, ())
        .acting_as(&moderator)
        .await
        .assert_redirect();
    comments
        .call_action::<Approve>(elsewhere.id, ())
        .acting_as(&moderator)
        .await
        .assert_not_found();
    assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    Ok(())
}
```

## Schema pages

Four helpers reach a [schema page](panel.md#schema-pages), at its slug, or under its cluster's path when it joins a [cluster](panel.md#clusters), as The Forge's Settings page lives at `/admin/website/settings`:

- `page::<SettingsPage>()` opens the page;
- `submit::<SettingsPage>(input)` saves the page's form, with `input` a `FormData` of the page's data;
- `call_page_action::<SettingsPage, PurgeCache>(input)` runs an action of the page's header, where `assert_page_action_visible` and `assert_page_action_hidden` look for it;
- `call_page_form_action::<SettingsPage, SendTestEmail>(input)` triggers one of the form's own actions (see [Form actions](#form-actions)).

These helpers build the page's URL from its own slug. A page that another panel registers at a slug of its own with [`page_with`](panel.md#pages-in-several-panels) is visited there through `app.get(SettingsPage::url_in::<Write>()?)`.

```rust,no_run,test_harness
use app::admin::pages::{InviteStaff, PurgeCache, SendTestEmail, Settings, SettingsPage};
use app::models::User;
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_keep_the_settings(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let settings = app.halogen().page_url::<SettingsPage>();

    app.halogen()
        .page::<SettingsPage>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_form_field_exists("site_name")
        .assert_page_action_visible::<PurgeCache>()
        .assert_page_action_hidden::<InviteStaff>();

    app.halogen()
        .submit::<SettingsPage>(
            FormData::new()
                .set(Settings::site_name, "The Forge")
                .set(Settings::contact_email, "editors@theforge.example"),
        )
        .acting_as(&editor)
        .from(&settings)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");

    app.halogen()
        .call_page_action::<SettingsPage, PurgeCache>(())
        .acting_as(&editor)
        .from(&settings)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The website's cache was purged.");

    let mail = mail::fake();
    app.halogen()
        .call_page_form_action::<SettingsPage, SendTestEmail>(
            FormData::new()
                .set(Settings::site_name, "The Forge")
                .set(Settings::contact_email, "desk@theforge.example"),
        )
        .acting_as(&editor)
        .await
        .assert_json_path("notification.status", "success");
    mail.assert_sent_where::<Message>(|sent| sent.has_to(&editor.email));
    Ok(())
}
```

Two checks guard a page action: the page's policy, and then the action's own `authorize`. Failing either one means `403`, which is also the answer for an action that `visible` hides or `disabled` disables, whereas an action name missing from the page, in the panel that the request goes to, means `404`. A page action that [requires a password confirmation](#password-confirmation), as The Forge's Invite staff does, runs only with `with_password_confirmed`.

A user whom the page's [`authorize_submit`](panel.md#who-may-submit) denies opens the same page without `page.hasSubmit`, with the denial's message in `page.submitDenial`, and a submit that they send anyway answers `403` with that message. The Forge's viewers and authors read the settings that way, under "Only editors change the settings.". A widget in the page's header or footer is read as on a dashboard (see [Widgets](#widgets)), and a [table under the form](panel.md#a-table-under-the-form) comes with the page, its state in the query string under `table`.

## Record pages

A [record page](resources.md#record-pages), `#[halogen::page(resource = PostResource, record)]`, belongs to one record of a resource, at `{panel}/{resource}/{key}/{slug}`, beside the record's View and edit pages. `record_page::<SeoPreviewPage>(key)` opens it for the record whose route key is `key`, and `submit_record_page::<ContactDetailsPage>(key, input)` saves a submitting one, with `input` a `FormData` of the page's data. The page is `Halogen/Pages/Show`, with the record under `record`, and its `subNavigation` and `breadcrumbs` props hold the record's other pages and the way back to its list. The record's policy authorizes the page, so a page that the user may not open answers `403` and is missing from their sub-navigation, and a page without a submit answers a save with `404`.

An editor at The Forge keeps a colleague's contact details current, and the save leaves the rest of the colleague's record, such as their role, as it was:

```rust,no_run,test_harness
use app::admin::pages::{Contact, ContactDetailsPage};
use app::models::{Role, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editor_keeps_a_colleagues_contact_details(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let author = User::factory().author().create().await?;

    app.halogen()
        .record_page::<ContactDetailsPage>(author.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Pages/Show")
        .equals("page.hasSubmit", true)
        .equals("subNavigation.2.label", "Contact details")
        .equals("subNavigation.2.isActive", true);

    app.halogen()
        .submit_record_page::<ContactDetailsPage>(
            author.id,
            FormData::new()
                .set(Contact::email, "desk@theforge.example")
                .set(Contact::timezone, Some("Asia/Tokyo".to_owned())),
        )
        .acting_as(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    assert_eq!(User::find_or_fail(author.id).await?.role, Role::Author);
    Ok(())
}
```

## Custom pages

Without a form, a [custom page](plugins.md#custom-pages) uses those of the schema page's helpers that don't need one. `page::<CalendarPage>()` opens it at its slug and `page_url::<CalendarPage>()` gives its URL. Its header lists actions through [`CustomPage::header_actions`](actions.md#on-a-custom-page), of the same `PageAction<P>` types that a schema page's header uses, and `call_page_action::<P, A>(input)` runs them. Whatever draws the page's content, `assert_page_action_visible` and `assert_page_action_hidden` read the `headerActions` prop, the list of actions that the user may see. A custom page that another panel registers at a slug of its own with `custom_page_with` opens there through `app.get(CalendarPage::url_in::<Write>()?)`.

The page's `CustomPage::Props` arrive under `props`, next to `title`, `maxContentWidth` and `headerActions`. Since no type of Halogen's describes them, `assert_halogen()` doesn't check them, and the test reads them with `equals` and `has`. The Calendar shows all of the staff the month's posts and meetups:

```rust,no_run,test_harness
use app::admin::pages::CalendarPage;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_open_the_calendar(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.halogen()
        .page::<CalendarPage>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Calendar")
        .equals("title", "Calendar")
        .has("props.weeks");
    Ok(())
}
```

A page with [parameters](plugins.md#parameters-and-partial-reloads) takes them in its URL's query string, which a visit through `app.get` sends, as `app.get("/admin/calendar?month=2026-01")` shows January. A [handler](plugins.md#handlers) of the page is a plain request: `app.post(MoveMeetup::url()?)` with the input as JSON sends it, and its answer is JSON, `422` with the fields' errors for invalid input, and `403` with the handler's message for a user whom its `authorize` refuses.

Refusals work as on a schema page, except that the page's `authorize` stands where a schema page's policy would: a user it refuses gets its `403` and its message, and the action's own `authorize` is never asked. For a custom page's action, `make:halogen-action --page` writes a test that runs the action `from(&app.halogen().page_url::<P>())` and follows the redirect back to the page and its toast.

## Dashboards

A [dashboard](panel.md#dashboards) is one of the panel's pages, and the page helpers reach it. `page::<AudienceDashboard>()` visits it at its slug. `page_url` returns its URL; the home dashboard's slug is empty, so its URL is the panel's own path, as `/admin`. `call_page_action::<D, A>(input)` runs an action of its header, and `assert_page_action_visible` and `assert_page_action_hidden` read that header from `dashboard.headerActions`. Its component is `Halogen/Dashboard`, whose `DashboardProps` hold the `dashboard` itself, with its `title`, `url`, `filters` and `widgets`, beside the `filters` that the widgets read and their `filterErrors`. The dashboard's `authorize` comes before everything else: a user whom it refuses gets `403` from the page, its actions and its options alike.

The filters travel in the query string, as `filters[category_id]=3`, and every request validates them before any widget reads them. Visit the page with them through `app.get`, since `page` goes to the page's URL alone. Invalid filters show their errors under `filterErrors`, and the widgets read the defaults instead. A chosen record's label, which the select shows before its options load, is under `optionLabels`.

`page_options::<D>(field)` fetches the options of a relationship select among the filters, from the dashboard's own `fields/{field}/options`, narrowed by the panel's `search`: the records of the related model's resource, within that resource's query scope, for a user whom it allows to `view_any`. A select whose options follow another filter takes that filter's value as `query([("parent", 3)])`, or a `parent[]` pair for each of several, in their order. A filter hidden from the user, or one that they may not change, answers `403`, and any other field `404`.

The community team's Audience dashboard is theirs alone, and its header clears the bounced readers out of the mailing list; the home dashboard counts one section's posts when the editor-in-chief picks it:

```rust,no_run,test_harness
use app::admin::dashboard::{AdminDashboard, AudienceDashboard, RemoveBouncedReaders};
use app::admin::widgets::NewSubscribers;
use app::models::{Category, Publication, Subscriber, SubscriberStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_community_team_clears_the_bounced_readers(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let author = User::factory().author().create().await?;
    Subscriber::factory().status(SubscriberStatus::Bounced).create().await?;

    app.halogen()
        .page::<AudienceDashboard>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .component("Halogen/Dashboard")
        .equals("dashboard.title", "Audience")
        .equals("dashboard.url", "/admin/audience")
        .assert_widget_visible::<NewSubscribers>()
        .assert_page_action_visible::<RemoveBouncedReaders>();
    app.halogen()
        .page::<AudienceDashboard>()
        .acting_as(&author)
        .await
        .assert_forbidden();

    app.halogen()
        .call_page_action::<AudienceDashboard, RemoveBouncedReaders>(())
        .acting_as(&moderator)
        .from(&app.halogen().page_url::<AudienceDashboard>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "One bounced reader was removed.");
    Ok(())
}

#[laravel::test]
async fn the_morning_reads_one_section(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let forge = Publication::factory().create().await?;
    let news = create!(Category { publication_id: forge.id, name: "News", slug: "news" }).await?;
    let home = app.halogen().tenant(&forge).page_url::<AdminDashboard>();

    app.get(format!("{home}?filters[category_id]={}", news.id))
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("filters.category_id", news.id)
        .equals("optionLabels.category_id", "News");
    app.get(format!("{home}?filters[category_id]=999999"))
        .acting_as(&admin)
        .await
        .assert_halogen()
        .has("filterErrors.category_id");

    let options = app
        .halogen()
        .tenant(&forge)
        .search("New")
        .page_options::<AdminDashboard>("category_id")
        .acting_as(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(options, json!([{ "value": news.id.to_string(), "label": "News" }]));
    Ok(())
}
```

## Widgets

A [widget](panel.md#widgets) goes by its type. `assert_widget_visible::<WriterFees>()` passes when the page shows the widget: a dashboard's, or one in the header or footer of a resource's page. `assert_widget_hidden::<WriterFees>()` passes when the page leaves it out, so that the user receives none of its data: its `can_view` keeps it from them, the resource of a table widget doesn't let them list its records, or a resource's widget that `on` places on other pages isn't placed on this one.

`widget_data::<W>().await` returns the widget's data, typed by its content: `schema::StatsOverview` for a `StatsOverviewWidget`, `schema::Chart` for a `ChartWidget`, and a custom widget's own props. The data arrives after the page, or for a chart once it scrolls into view, so `widget_data` sends the reload that fetches it, unless the widget is eager and its data came with the page. A table widget shows a resource's table, which the tests of that resource's list cover, so `widget_data` on a table widget doesn't compile.

```rust,no_run,test_harness
use app::admin::dashboard::AdminDashboard;
use app::admin::resources::PostResource;
use app::admin::widgets::{AudienceOverview, PostsPerWeek, WriterFees};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_see_no_pay(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = User::factory().author().create().await?;
    create!(Post::factory().published() { user: &author, fee: 1_500_000 }).await?;

    let dashboard = app.halogen().page::<AdminDashboard>().acting_as(&author).await.assert_halogen();
    dashboard.assert_widget_hidden::<WriterFees>();
    assert_eq!(dashboard.widget_data::<AudienceOverview>().await.stats[0].label, "Pending comments");

    let home = app.halogen().page::<AdminDashboard>().acting_as(&admin).await.assert_halogen();
    assert_eq!(home.widget_data::<WriterFees>().await.stats[0].value, 1_500_000);

    let posts = app.halogen().index::<PostResource>().acting_as(&author).await.assert_halogen();
    let chart = posts.assert_widget_visible::<PostsPerWeek>().widget_data::<PostsPerWeek>().await;
    assert_eq!(chart.datasets[0].data.iter().sum::<f64>(), 1.0);
    Ok(())
}
```

## Write events

Creates, updates, deletes and action runs each dispatch a [write event](resources.md#transactions-and-write-events), one of `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. With the framework's event fake recording, `assert_write_event::<E>(&events, matches)` looks for an event of type `E` that the closure accepts, and when there is none, lists all the events recorded:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_save_dispatches_its_changes(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;

    let events = event::fake();
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Renamed"))
        .acting_as(&author)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(author.id) && event.change("title").is_some_and(|change| change.new == "Renamed")
    });
    Ok(())
}
```

Write events are dispatched within the panel's transaction and reach the fake on commit, so nothing is recorded for a write that a hook rolled back. Neither does a save without changes, such as the autosave of a form nobody touched, dispatch `RecordUpdated`, as the framework's `events.assert_not_dispatched::<RecordUpdated>()` confirms. While the fake records them, no listener hears the events, the panel's own included, so a run under the fake offers no [undo](#undoing-a-run) and leaves no entry in the [activity log](activity-log.md#testing). A store-backed resource's writes dispatch the same events, with the record's key as the store names it.

## Security events

The panel's [security events](security.md#security-events) record logins that fail and logins that succeed, lockouts, logouts, sign-ups, requests for a password reset and the resets themselves, email changes and their reversals, password confirmations, impersonations, authorization denials, the downloads of exports and the starts of imports. `assert_security_event::<E>(&events, matches)` checks them the way `assert_write_event` checks writes:

```rust,no_run,test_harness
use app::models::User;
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_wrong_password_is_on_the_trail(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;

    let events = event::fake();
    app.post("/admin/login")
        .json(json!({ "email": ann.email, "password": "wrong" }))
        .await
        .assert_unprocessable();
    assert_security_event::<LoginFailed>(&events, |event| event.login == ann.email);
    Ok(())
}
```

## Database notifications

Whether `send_to_database` sends them or the application's own notification does through a `#[via(halogen::Database)]` method, [database notifications](panel.md#database-notifications) go over laravel-rust's notification channels, so the framework's notification fake catches them before anything is stored. `assert_database_notification_sent::<T>(&user, matches)` checks what the user would have stored, `T` being the sent notification's type, `halogen::Notification` or the application's, and `assert_database_notification_not_sent::<T>(&user)` checks that nothing reached the user.

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Notification;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn publishing_tells_the_contributor(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let contributor = User::factory().contributor().create().await?;
    let post = create!(Post::factory() { user: &contributor }).await?;

    let notifications = notification::fake();
    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .await
        .assert_redirect();
    notifications
        .assert_database_notification_sent::<Notification>(&contributor, |notification| notification.title == "Published")
        .assert_database_notification_not_sent::<Notification>(&editor);
    Ok(())
}
```

The closure gets the `halogen::schema::Notification` that the user's drawer would show, with its `title`, `body`, `status`, `icon` and `actions`. Sent at once or queued, a notification counts the same. One that `notification::to(&users).queue(..)` queues inside a transaction counts when the transaction commits, and not at all if it rolls back.

With no fake in place, the notification lands in the user's drawer. Each page carries the number of unread ones as `unreadDatabaseNotificationsCount`, while the drawer requests the `databaseNotifications` prop on its own, which `reload_only(&["databaseNotifications"])` loads.

## Discussions

A [discussion](discussions.md) is JSON requests beside the pages of its record or its page, and these helpers send them as its side sheet does:

- `discussion::<R>(key)` reads the newest page of a record's discussion, a `DiscussionThread`, and `page_discussion::<P>()` the newest page of the page `P`'s;
- `post_message::<R>(key, message)` posts a `MessageInput` in a record's discussion, and `post_page_message::<P>(message)` in a page's: `MessageInput::new(body)`, a reply with `reply_to(id)`, and its mentions with `mention(&user)`, as the picker sends them, or `mention_key(key)`, as a forged request might. Each answers `201` with a `DiscussionPosted`, whose `unnotified` holds the mentions that notified nobody;
- `mention_candidates::<R>(key, search)` reads the picker's candidates, the users who may read the record.

Each runs as a user with `acting_as`, in the panel that `panel::<Write>()` names or else in `Admin`, and answers as the record's or the page's own requests would refuse the user: `404` outside their query scope, and `403` when the policy doesn't let them read or, for a post, discuss the record. In a panel with tenancy, a page's discussion is the thread of the request's tenant, so a page's messages posted under one tenant never show under another.

What a message notifies goes through the framework's fakes, and the prelude reads each:

- under `laravel::notification::fake()`, `DiscussionNotificationAssertions` passes `assert_discussion_notified(&user)` when a discussion's notification was queued to the user, `assert_discussion_notified_where(&user, |notification| ..)` when one was that the closure accepts, and `assert_not_notified(&user)` when none was. `deliver_discussion_notification(&user)` delivers the first one queued to the user as the queue's worker would, through the panel that the message was posted in, checking again that they may open that panel and read the discussion, so a test that takes the user's access away first sees the delivery dropped, and a delivered notification's Open action leads into the panel that it came from;
- under `laravel::mail::fake()`, a delivery with the panel's `discussion_mail` queues its email, and `DiscussionMailAssertions` passes `assert_discussion_mailed(&user)` and `assert_discussion_not_mailed(&user)`;
- under `laravel::broadcast::fake()`, `DiscussionBroadcastAssertions::assert_discussion_broadcast::<R, User>(key)` passes when a message's post, edit or delete broadcast its ID on the record's channel.

[Discussions](discussions.md#testing) shows The Forge's test of a mention that reaches the reviewer by email and notifies nobody who can't read the post.

## Collaborative fields

A [collaborative field's](fields.md#writing-together) document syncs through JSON requests of its own, which three helpers send as the editor does, each naming the resource, the record's route key and the field by its model's column:

- `collaboration_draft::<R>(key, field)` fetches the draft's whole state, a `CollaborationSync`, or `null` before the document has a draft;
- `start_draft::<R>(key, field, &update)` starts the draft from a Yjs update, as the first browser to open the form does from the field's saved value, and answers whether the draft took it, which it doesn't once another browser started it;
- `sync_draft::<R>(key, field, &update)` sends a user's edits, and answers whether the draft took them, which it doesn't while the document has no draft.

The updates are Yjs's first encoding, which the `yrs` crate writes. Each request asks what joining the document asks: the policy's `update` on the record, within the user's query scope, a form that isn't locked, and a field that the user may write on the edit page. A user refused any of these gets `403`, and a field that isn't collaborative, or a panel without drafts, `404`.

Under `laravel::broadcast::fake()`, `CollaborationAssertions` reads what reached the document's channel: `assert_draft_synced::<R, User>(key, field)` passes when an update reached the draft and was relayed to the other browsers without writing the record, `assert_draft_not_synced::<R, User>(key, field)` when none was, and `assert_attachments_settled::<R, User>(key, field)` when a save of the record put the stored paths of the images attached in the document in place of their tokens, for every open editor. The save itself is the record's own, through `update`.

## Realtime

`laravel::broadcast::fake()` records what a panel that [broadcasts](panel.md#realtime) sends, and `BroadcastAssertions` asserts on it: `assert_record_broadcast::<PostResource, User>(post.id)` checks that a write broadcast a `RecordsChanged` for the record on its resource's channel and on its own, and `assert_notification_broadcast(&author, "Published")` that a notification reached its user's open panels. A test that builds the application with Reverb's settings finds each live prop's channel in the page's metadata, and asks `POST /admin/forge/broadcasting/auth`, The Forge's endpoint, for a channel as each user, so that only the users whom the policy allows subscribe. What the forms tell one another of their fields goes from browser to browser and never reaches the server, so the browser tests check it. A discussion's messages and a collaborative field's updates have assertions of their own (see [Discussions](#discussions) and [Collaborative fields](#collaborative-fields)).

## Exports and imports

### Exporting

`export::<R>()` starts the list's [export](resources.md#exports-and-imports) as its dialog does when the user confirms it unchanged: the records that the query string's search, filters, tab and sort select, the columns that the dialog checks as it opens, and its first kind of file. `export_with::<R>(choice)` starts it with what the user picks in the dialog instead. An `ExportChoice` is the dialog as it opens until its methods change it:

- `columns(["email"])` checks the columns of those names alone, a relation column by its name in the table, such as `tags__name` or `comments_count`;
- `format(ExportFormat::Xlsx)` picks the kind of file;
- `keys([ann.id, chi.id])` exports those records alone, as `ExportBulkAction` exports a selection.

A column that the export doesn't offer answers `422`, and a user whom the policy doesn't let export gets `403`. A list within the export's row cap streams a CSV file during the request: the answer redirects to a link that works once, which `follow_redirects()` downloads. An export that writes an XLSX file, one that is always queued, and a list above the row cap run over a queue batch instead, and go back to the list with a toast; once the batch has written the file, a database notification links the user to it. The framework's queue fake holds the batch without running it, and `assert_export_queued::<R, _>(jobs)` checks that it was queued with that many jobs, one for each 10,000 records of the list's order. `queued_export::<R, _>()` hands back those jobs and the batch's callback, which `app.job(..)` and `app.callback(..)` run one at a time, so that a test changes the list between them: The Forge drafts posts while the jobs of an export of 50,001 posts run, and checks that the file holds each of the others once. Once the panel's `exports_retention`, a week unless set, has passed, that link answers `410` with a page that says the file expired, which a test reaches with `app.travel(..)` instead of waiting. In a panel without database notifications, a list above the row cap isn't exported, and its toast asks the user to narrow it.

`export_rows::<R>(&user)` reads an export without a request, a file or a queue: the rows as its CSV file holds them, for the records that the panel's search, sort and filters select, under the table's defaults and up to the export's row cap. The header row comes first, then each record's row as a list of its cells. A cell that a spreadsheet would evaluate as a formula keeps the leading `'` that makes it text. `export_rows_with::<R>(&user, choice)` reads the rows of the columns and the records that an `ExportChoice` picks, always as CSV, whatever kind of file the choice names. Both refuse as the export's request does: `404` when the resource has no export, `403` when the user may not export its records or use the panel, and `422` for a column that the export doesn't offer.

The Forge's community team sends a sponsor the readers picked for its report, and only admins and moderators export the mailing list:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, User};
use halogen::export::ExportFormat;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sponsors_report_holds_the_readers_picked_for_it(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let ann = create!(Subscriber::factory() { email: "ann@example.com" }).await?;
    create!(Subscriber::factory() { email: "bao@example.com" }).await?;
    let chi = create!(Subscriber::factory() { email: "chi@example.com" }).await?;

    let choice = ExportChoice::new().columns(["email"]).keys([ann.id, chi.id]);
    let rows = app.halogen().export_rows_with::<SubscriberResource>(&moderator, choice).await?;
    assert_eq!(rows, [["Email"], ["ann@example.com"], ["chi@example.com"]]);

    let queue = queue::fake();
    app.halogen()
        .export_with::<SubscriberResource>(ExportChoice::new().keys([ann.id]).format(ExportFormat::Xlsx))
        .acting_as(&moderator)
        .await
        .assert_redirect();
    queue.assert_export_queued::<SubscriberResource, _>(1);

    let editor = User::factory().editor().create().await?;
    app.halogen()
        .export_with::<SubscriberResource>(ExportChoice::new().keys([ann.id]))
        .acting_as(&editor)
        .await
        .assert_forbidden();
    Ok(())
}
```

### Importing

`import::<R>(file, mapping)` sends a file as the import dialog does. `file` is anything that is `AsRef<[u8]>`: CSV text, the bytes of a CSV file in another encoding, such as Windows-1252, or the bytes of an Excel workbook. The helper names the file by its bytes, `import.xlsx` when they start as a workbook's archive does and `import.csv` otherwise. An `ImportMapping`, typed by the model's columns, assigns the file's headers to the import's columns, as `ImportMapping::new().column(Subscriber::first_name, "Name")`. A column that the mapping leaves out reads the header that matches its name, its label or one of its guesses, whatever its case.

The file is read and checked during the request, so its refusals come back at once, as `422` on `file`: a file that is neither CSV nor a workbook, one past a cap of the import's bytes or rows or of the panel's columns or cell bytes, a workbook that unpacks past its cap, and a file without rows. A file that lacks a column which the import requires is a `422` too, under `mapping.<column>`. The user needs the policy's [import ability](resources.md#exports-and-imports), or gets `403`.

An import runs on its resource's durable workflow, `<R as DurableImport>::Workflow`, which the framework's workflow fake records without running, so `assert_started` checks that the import started. Without the fake, the tests' `sync` queue runs the workflow, its batches' jobs and its notification within the request, so the test can assert on the records written and, with the notification fake, on the notification that tells the user who started the import how it went and links them to its file of failed rows:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, User};
use halogen::import::DurableImport;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::workflow;
use rust_xlsxwriter::Workbook;

#[laravel::test]
async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let sheet = "email,Name\nann@example.com,Ann\nbao@example.com,Bao\n";

    let workflows = workflow::fake();
    app.halogen()
        .import::<SubscriberResource>(sheet, ImportMapping::new().column(Subscriber::first_name, "Name"))
        .acting_as(&moderator)
        .await
        .assert_redirect();
    workflows.assert_started::<<SubscriberResource as DurableImport>::Workflow>();
    Ok(())
}

#[laravel::test]
async fn a_meetups_workbook_adds_its_readers(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Sign-ups")?;
    sheet.write_string(0, 0, "Email address")?;
    sheet.write_string(0, 1, "First name")?;
    sheet.write_string(1, 0, "mai@example.com")?;
    sheet.write_string(1, 1, "Mai")?;

    app.halogen()
        .import::<SubscriberResource>(workbook.save_to_buffer()?, ImportMapping::new())
        .acting_as(&moderator)
        .await
        .assert_redirect();
    let mai = Subscriber::first_where(Subscriber::email.eq("mai@example.com")).await?.expect("Mai is added");
    assert_eq!(mai.first_name, "Mai");
    Ok(())
}
```

To see what an import makes of a single row, `import_row::<R>(&user, cells, mapping)` writes it the way a job of the batch would, but with no file, no queue and no notification. In `cells`, each of the file's headers comes paired with the row's value. You get `ImportOutcome::Imported` if the row created or updated a record, or else `ImportOutcome::Failed` with the reason that the file of failed rows would list: the fields' validation messages, or the policy's. It errs wherever the import's request would: `404` for a resource without an import, `403` for a user who may not import or use the panel, and a validation error for a row missing a column that the import requires. A server error during the write is returned as an error, not turned into the row's reason, so that the test shows what caused it.

```rust,no_run,test_harness
use app::admin::resources::{PostResource, SubscriberResource};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn rows_come_in_and_go_out(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let editor = User::factory().editor().create().await?;
    create!(Post::factory().published() { user: &editor, title: "Rust tips" }).await?;

    let added = app
        .halogen()
        .import_row::<SubscriberResource>(&moderator, [("Email", "ann@example.com"), ("First name", "Ann")], ImportMapping::new())
        .await?;
    assert_eq!(added, ImportOutcome::Imported);
    let refused = app
        .halogen()
        .import_row::<SubscriberResource>(&moderator, [("Email", "not an address"), ("First name", "Carl")], ImportMapping::new())
        .await?;
    assert_eq!(refused, ImportOutcome::Failed("The email field must be a valid email address.".into()));

    let rows = app.halogen().filter(Post::published, true).export_rows::<PostResource>(&editor).await?;
    assert_eq!(rows[0][1], "Title");
    assert_eq!(rows[1][1], "Rust tips");
    Ok(())
}
```

## Reference

### Requests

Each request helper of a `TestPanel`, with what it sends to the panel `Admin` at `/admin`; after `panel::<Write>()`, the same requests go under that panel's path, and after `tenant(&publication)`, under that tenant. For a resource's pages and selects:

| Helper | Sends |
|---|---|
| `index::<PostResource>()` | `GET /admin/posts` |
| `create::<PostResource>()` | `GET /admin/posts/create`, or for a simple resource `GET /admin/tags?create=1`, its list with the create modal open |
| `show::<PostResource>(key)` | `GET /admin/posts/{key}`, the View page |
| `edit::<PostResource>(key)` | `GET /admin/posts/{key}/edit`, or for a simple resource `GET /admin/tags?edit={key}`, its list with the record's edit modal open |
| `options::<PostResource>(field)` | `GET /admin/posts/fields/{field}/options` |
| `filter_options::<PostResource>(filter)` | `GET /admin/posts/filters/{filter}/options` |
| `option_form::<PostResource>(field)` | `GET /admin/posts/fields/{field}/option-form`, the select's create form |
| `edit_option_form::<PostResource>(field, key)` | `GET /admin/posts/fields/{field}/option-form/{key}`, the select's edit form for the chosen record |

For writes and form requests:

| Helper | Sends |
|---|---|
| `store::<PostResource>(input)` | `POST /admin/posts`, with `input`, a `FormData<Post>`, as JSON |
| `store_raw::<PostResource>(json)` | `POST /admin/posts`, with any JSON |
| `update::<PostResource>(key, input)` | `PATCH /admin/posts/{key}`, with `input`, a `FormData<Post>`, as JSON |
| `update_raw::<PostResource>(key, json)` | `PATCH /admin/posts/{key}`, with any JSON |
| `autosave::<PostResource>(key, input)` | `PATCH /admin/posts/{key}?_autosave=1`, with `input`, a `FormData<Post>`, as JSON |
| `update_column::<CommentResource, _>(key, column, value)` | `PATCH /admin/comments/{key}/columns/{name}`, with `{ "value": ..., "version": ... }`, the version when `versions` gives the record's |
| `create_option::<PostResource, Tag>(field, input)` | `POST /admin/posts/fields/{field}/option-form`, with `input`, a `FormData<Tag>`, as JSON |
| `update_option::<PostResource, Tag>(field, key, input)` | `PATCH /admin/posts/fields/{field}/option-form/{key}`, with `input`, a `FormData<Tag>`, as JSON |
| `form_state::<PostResource>(input)` | A `TestFormState` for `POST /admin/posts/form-state`, built with `set`, `record` and `acting_as`, that answers a `FormStateResponse` |
| `call_form_action::<StaffResource, RegenerateApiToken>(input)` | A `TestFormAction` for `POST /admin/staff/form-actions/regenerate-api-token`, built with `record` and `acting_as`, that answers a `FormStateResponse` |
| `export::<PostResource>()` | `POST /admin/posts/exports`, with the query string in the body |
| `export_with::<PostResource>(choice)` | `POST /admin/posts/exports`, with the query string and the `columns`, `format` and `keys` that an `ExportChoice` picks |
| `import::<PostResource>(file, mapping)` | `POST /admin/posts/import`, a multipart form of `file`, named `import.xlsx` or `import.csv` by its bytes, and `mapping[column]`, from an `ImportMapping<Post>` |
| `save_view::<PostResource>(choice)` | `POST /admin/posts/saved-views` from the list, with the query string and the `name`, `layout`, `shared` and `isDefault` that a `SavedViewChoice` picks |
| `update_view::<PostResource>(&id, changes)` | `PATCH /admin/posts/saved-views/{id}` from the list, with what a `SavedViewChanges` sets |
| `delete_view::<PostResource>(&id)` | `DELETE /admin/posts/saved-views/{id}` from the list |

For actions:

| Helper | Sends |
|---|---|
| `call_action::<PostResource, Publish>(key, input)` | `POST /admin/posts/{key}/actions/publish`, with `input` as JSON, and `?version=…` when `versions` gives the record's |
| `call_resource_action::<PostResource, SyncPartnerFeed>(input)` | `POST /admin/posts/actions/sync-partner-feed`, with `input` as JSON |
| `call_bulk_action::<PostResource, PublishSelected>(keys, input)` | `POST /admin/posts/bulk-actions/publish-selected`, with `{ "keys": [...], "input": {...} }` |
| `call_bulk_action_on_matching::<PostResource, PublishSelected>(input)` | `POST /admin/posts/bulk-actions/publish-selected`, with `{ "all": true, "input": {...} }` |
| `call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>(except, input)` | `POST /admin/subscribers/bulk-actions/unsubscribe-selected`, with `{ "all": true, "except": [...], "input": {...} }` |
| `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>(keys, input)` | `POST /admin/subscribers/bulk-actions/email-selected-subscribers`, with `{ "keys": [...], "input": {...} }` |
| `global_search(search)` | `GET /admin/global-search?search=…` |

For discussions and a record's collaborative fields:

| Helper | Sends |
|---|---|
| `discussion::<PostResource>(key)` | `GET /admin/posts/{key}/discussion`, as JSON |
| `post_message::<PostResource>(key, message)` | `POST /admin/posts/{key}/discussion`, with a `MessageInput` as JSON |
| `mention_candidates::<PostResource>(key, search)` | `GET /admin/posts/{key}/discussion/mentions?search=…` |
| `page_discussion::<BoardPage>()` | `GET /admin/board/discussion`, as JSON, the discussion of a page, under its cluster's path when it joins one |
| `post_page_message::<BoardPage>(message)` | `POST /admin/board/discussion`, with a `MessageInput` as JSON |
| `collaboration_draft::<PostResource>(key, field)` | `GET /admin/posts/{key}/fields/{field}/collaboration`, as JSON |
| `start_draft::<PostResource>(key, field, &update)` | `POST /admin/posts/{key}/fields/{field}/collaboration`, with the update in base64 and `"initial": true` |
| `sync_draft::<PostResource>(key, field, &update)` | `POST /admin/posts/{key}/fields/{field}/collaboration`, with the update in base64 and `"initial": false` |

For a record's other pages, and for pages, schema, custom or dashboard:

| Helper | Sends |
|---|---|
| `relation_manager::<StaffResource, PostsRelationManager>(key)` | A `TestRelationManager` for `/admin/staff/{key}/relations/posts`, with `page()`, `reload(version)`, `store`, `edit`, `update`, `view`, `call_action`, `call_bulk_action`, `link`, `linkable`, `options`, `page_url()` and `prop()`, whose `page()` opens the edit page's tab, `/admin/staff/{key}/edit?relation=posts`, or the relation page, as `/admin/posts/{key}/comments` |
| `record_page::<SeoPreviewPage>(key)` | `GET /admin/posts/{key}/seo-preview`, for a record page (`#[halogen::page(resource = PostResource, record)]`) |
| `submit_record_page::<ContactDetailsPage>(key, input)` | `PATCH /admin/staff/{key}/contact-details`, with `input`, a `FormData` of the record page's data, as JSON |
| `page::<CalendarPage>()` | `GET /admin/calendar`, for a schema page (`#[halogen::page]`), a custom page (`impl CustomPage`) or a dashboard (`impl Dashboard`), whose home dashboard is at `GET /admin`; a page in a cluster is under the cluster's path, as `GET /admin/website/settings` |
| `submit::<SettingsPage>(input)` | `PATCH /admin/website/settings`, with `input`, a `FormData` of the schema page's data, as JSON |
| `call_page_action::<SettingsPage, PurgeCache>(input)` | `POST /admin/website/settings/actions/purge-cache`, with `input` as JSON, for an action in the header of a schema page, a custom page or a dashboard |
| `call_page_form_action::<SettingsPage, SendTestEmail>(input)` | A `TestFormAction` for `POST /admin/website/settings/form-actions/send-test-email`, with `input`, a `FormData` of the schema page's data |
| `page_options::<AdminDashboard>(field)` | `GET /admin/fields/{field}/options`, the options of a relationship select among a dashboard's filters, under `/admin/{slug}` for a dashboard at a slug of its own |

`search`, `sort`, `sort_relationship`, `sort_computed`, `filter`, `filter_relationship`, `filter_named` and `query` add to the query string of the resource requests and the `page_options` that follow them, and an export and a saved view carry that query string in their bodies. A page's visit, save and actions go to the page's URL alone. `versions` gives the records' versions to the action runs and cell writes that follow it, `under::<MeetupResource>(key)` puts the resource requests that follow it under a parent record, for a nested resource, `panel::<Write>()` sends them to another panel than `Admin`, at its path and on its domain, and points the activity log's assertions at that panel's log (see [Visiting pages](#visiting-pages)), and `tenant(&publication)` sends them under one of the panel's tenants, at its path or on its host (see [Tenants](#tenants)). `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the pages' URLs.

### Helpers without a request

| Helper | Does |
|---|---|
| `import_row::<R>(&user, cells, mapping).await` | Writes one row of `R`'s import as `user`, and answers an `ImportOutcome` (see [Exports and imports](#exports-and-imports)). |
| `export_rows::<R>(&user).await` | Reads the rows of `R`'s export as `user`, for the records that the query string selects. |
| `export_rows_with::<R>(&user, choice).await` | Reads them with the columns and the records that an `ExportChoice` picks, as CSV. |
| `app_authentication_code(&user)` | The code that the user's authenticator app shows now (see [Multi-factor authentication](#multi-factor-authentication)). |
| `assert_panel_boots(&panel)` | Asserts that the panel, of any ID type, boots (see [The boot check](#the-boot-check)). |
| `assert_plugin_conforms::<User, P, R>()` | Asserts that the plugin `P` meets the panel's contract, in a panel that the renderer `R` draws. |
| `assert_store_conforms::<S, U>(&app, fixtures).await` | Asserts that the record store `S` keeps the store contract for the fixtures' user (see [Record stores](#record-stores)). |
| `assert_renderer_conforms::<R>()` | Asserts that the renderer `R` keeps the renderer contract (see [A renderer's contract](#a-renderers-contract)). |
| `assert_resource_smoke::<R>(&app, &user, denied, factory).await` | Asserts that `R` works end to end and refuses what its policy denies (see [Smoke tests](#smoke-tests)). |
| `assert_tenant_isolation::<R, _>(&app, &user, &own_tenant, &other_record).await` | Asserts that no request of the panel under `own_tenant` reaches `other_record`, a record of another tenant, or writes to it (see [Tenants](#tenants)). |
| `assert_tenant_owns::<R, _>(&app, &user, &own_tenant, forged, foreign).await` | Asserts that a create with a forged ownership column saves under `own_tenant`, and that each create with another tenant's relationship values is refused (see [Tenants](#tenants)). |
| `assert_schema_snapshot::<R>(&user, role).await` | Asserts that `role`'s view of `R` matches `tests/snapshots/<slug>.<role>.json` (see [Schema snapshots](#schema-snapshots)). |
| `assert_write_event::<E>(&events, matches)` | Asserts that a matching write event `E` was dispatched (see [Write events](#write-events)). |
| `assert_security_event::<E>(&events, matches)` | Asserts that a matching security event `E` was dispatched (see [Security events](#security-events)). |

### The prelude

Through `halogen::testing::prelude`, the framework's types gain Halogen's methods from these traits:

| Trait | Extends | With |
|---|---|---|
| `InteractsWithHalogen` | `Application` | `app.halogen()`, then `panel::<Write>()` for another panel |
| `AssertsHalogenPages` | `TestResponse` | `response.assert_halogen()` |
| `SubmitsHalogenForms` | `TestRequest` | `request.submitted_from(page)` |
| `PassesMultiFactorChallenges` | `TestRequest` | `request.with_multi_factor_challenge_passed(&user)` |
| `ConfirmsPasswords` | `TestRequest` | `request.with_password_confirmed(&user)` (see [Password confirmation](#password-confirmation)) |
| `ImpersonatesUsers` | `TestRequest` | `request.impersonated_by(&impersonator)` (see [Impersonation](#impersonation)) |
| `AssertsImpersonation` | `TestResponse` | `impersonation_url()`, `assert_impersonated_by(&impersonator)`, `assert_not_impersonating()` |
| `EmailAuthenticationCodes` | the mail fake | `email_authentication_code(&user)` |
| `EmailChangeLinks` | the mail fake | `email_change_verification_url(email)`, `email_change_revert_url(&user)` (see [Email change](#email-change)) |
| `DatabaseNotificationAssertions` | the notification fake | `assert_database_notification_sent::<T>(&user, matches)`, `assert_database_notification_not_sent::<T>(&user)` |
| `DiscussionNotificationAssertions` | the notification fake | `assert_discussion_notified(&user)`, `assert_discussion_notified_where(&user, matches)`, `assert_not_notified(&user)`, `deliver_discussion_notification(&user)` (see [Discussions](#discussions)) |
| `DiscussionMailAssertions` | the mail fake | `assert_discussion_mailed(&user)`, `assert_discussion_not_mailed(&user)` |
| `DiscussionBroadcastAssertions` | the broadcast fake | `assert_discussion_broadcast::<R, U>(key)` |
| `CollaborationAssertions` | the broadcast fake | `assert_draft_synced::<R, U>(key, field)`, `assert_draft_not_synced::<R, U>(key, field)`, `assert_attachments_settled::<R, U>(key, field)` (see [Collaborative fields](#collaborative-fields)) |
| `BatchAssertions` | the queue fake | `assert_export_queued::<R, _>(jobs)`, `queued_export::<R, _>()` |
| `QueueAssertions` | the queue fake | `assert_action_queued::<A>()`, `assert_bulk_batch(jobs)`, `queued_run::<R, _>()` |
| `RunsImportWorkflows` | `Application` | `app.run_import_workflow::<R>(user, import)`, which advances an import's workflow step by step |
| `BroadcastAssertions` | the broadcast fake | `assert_record_broadcast::<R, U>(key)`, `assert_notification_broadcast(&user, title)` |
| `AssertsGlobalSearch` | `TestResponse` | `response.assert_global_search()` |
| `ActivityLogAssertions` | `TestPanel` | `assert_activity_logged::<R>(&key, matches)`, `assert_activity_not_logged::<R>(&key)`, on the log of the panel that the `TestPanel` names (see [Activity log](activity-log.md#testing)) |

With them come the types `TestPanel`, `TestRelationManager`, `TestFormState`, `TestFormAction`, `FormStateResponse`, `AssertableHalogenPage`, `FormData`, `ExportChoice`, `ImportMapping`, `ImportOutcome`, `SavedViewChoice`, `MessageInput`, `StoreFixtures`, `SortDirection` and `Outcome`, and the functions `app_authentication_code`, `assert_panel_boots`, `assert_plugin_conforms`, `assert_store_conforms`, `assert_resource_smoke`, `assert_tenant_isolation`, `assert_tenant_owns`, `assert_schema_snapshot`, `assert_write_event` and `assert_security_event`. `assert_renderer_conforms` stays outside it, since only a renderer's crate calls it, as `halogen::testing::assert_renderer_conforms`. The rest of `halogen::testing` is `IntoInput`, the values that `FormData::set` takes for a field; `WidgetData`, which types `widget_data` by a widget's content; and `TableOf` and `Of`, which tie a `TestPanel` to the model whose table its query string names.
