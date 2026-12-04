# Halogen

Halogen is an admin panel framework for [Laravel for Rust](https://laravel.com/rust), in the spirit of [Filament](https://filamentphp.com): "Filament, but type-safe and a real SPA".

You declare resources in Rust with fluent builders bound to your models' typed columns, so a field on a column that doesn't exist, or a `Toggle` on a text column, is a compile error. The builders produce a versioned JSON schema that travels to the browser as Inertia props, and a prebuilt React bundle embedded in the crate renders it. Your app needs no Node, no Vite config and no frontend code for the panel.

> **Status:** in development, and not yet published. It covers CRUD resources with typed fields, layouts and field conditions, tables with search, sort, filters, pagination and bulk delete, a login page and test helpers. Nothing goes to crates.io or npm until every phase that 1.0 needs is done (see the [roadmap](docs/roadmap/README.md)), and until then any change may break your code. Read [what Halogen doesn't do yet](#what-halogen-doesnt-do-yet) before you build on it.

- [Requirements](#requirements)
- [Installation](#installation)
- [The panel and its policy](#the-panel-and-its-policy)
- [Your first resource](#your-first-resource)
- [Running the panel](#running-the-panel)
- [Fields, layouts, columns and filters](#fields-layouts-columns-and-filters)
- [What Halogen doesn't do yet](#what-halogen-doesnt-do-yet)
- [Versioning](#versioning)
- [Contributing](#contributing)

For a longer walkthrough that adds a second resource with a relationship, filters and extra validation, read [Getting started](docs/getting-started.md). [Testing](docs/testing.md) shows how to test a panel from your feature tests.

## Requirements

- A Laravel for Rust application on `laravel-rust` 0.2.0 or later, with a database driver feature such as `database-postgres`. The application created by `laravel new example-app --rust` is the starting point this guide assumes: a `User` model in `src/models/user.rs` and session authentication configured in `src/app.rs`. The [Laravel for Rust installation guide](https://github.com/laravel/rust-framework/blob/0.x/docs/installation.md) shows how to create one.
- Rust 1.99 or later, which Laravel for Rust needs too.
- Node is not needed for the panel. Your application may still use it for its own frontend.

## Installation

Halogen isn't on crates.io yet, so add it to your application from its repository:

```shell
cargo add halogen --git https://github.com/halogenhq/halogen
```

Halogen's commands come with a service provider. Register it in `src/app.rs`, with a `with_providers` call at the end of the builder in `configure`:

```rust
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // .with_migrations(..), .with_auth(..), .with_routing(..) and .with_middleware(..)
        // stay as they are.
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider);
        })
}
```

`HalogenServiceProvider` registers `halogen:install` and the `make:halogen-*` generators, and nothing else. Now install the panel:

```shell
laravel halogen:install
```

The command creates the panel, its policy, a test that it boots and a command to create its users, and registers the panel:

- `src/policies/admin.rs` holds `AdminPolicy`, which `src/policies/mod.rs` exports.
- `src/admin/mod.rs` holds the panel, and `src/admin/resources/mod.rs` its resources, none yet.
- `src/lib.rs` declares the `admin` and `policies` modules.
- `src/app.rs` imports `crate::admin` and adds `providers.add(admin::panel());` to `with_providers`.
- `tests/panel_boots.rs` runs `halogen::testing::assert_panel_boots` on the panel, the checks that its boot runs: a resource added later with a slug that another resource has, an empty label or a relationship whose model has no resource fails `cargo test` with a list of every problem, as it would fail the boot.
- `src/console/make_halogen_user.rs` is your application's own `make:halogen-user`, which `src/console/mod.rs` declares. It creates a user from your `User` model, so Halogen itself needs no database driver: `laravel make:halogen-user --name Ann --email ann@example.com --verified` asks for the password without showing it, or takes `--password`. When your `User` has a required column that the command can't fill, such as a role, it prints the code to finish instead.

It leaves the files that exist as they are, so running it again changes nothing. When it can't edit a file safely, it prints the code to add instead. You can keep `HalogenServiceProvider` registered: the panel registers the same commands, so the two don't conflict.

For coding agents, `laravel halogen:install --agents` also writes the `halogen` skill to `.agents/skills/halogen/`. It teaches Halogen and the Halogen names of Filament's, and its `scripts/docs-path.sh` prints the directory of the docs that ship with the Halogen version in your `Cargo.lock`.

## The panel and its policy

Only the users that a policy allows may enter the panel. `halogen:install` wrote this one in `src/policies/admin.rs`:

```rust
use laravel::auth::policy;

use crate::models::User;

pub struct AdminPolicy;

/// Lets users with a verified email address into the panel, in the local environment only.
/// Replace it with your own rule, such as an `is_admin` column.
#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        laravel::config().app.env.is_local() && user.email_verified_at.is_some()
    }
}
```

It lets in every user with a verified email address while `APP_ENV` is `local`, which is enough to try the panel, and nobody in any other environment. If your `User` model has no `email_verified_at` column, it checks only the environment. Before you deploy, replace it with your own rule, such as an `is_admin` column on your users.

The panel is in `src/admin/mod.rs`. A panel is a [service provider](https://github.com/laravel/rust-framework/blob/0.x/docs/packages.md) that mounts its pages, its login page and its assets at `/admin`:

```rust
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
}
```

The panel brings its own routes and middleware, so don't add it to your `web` routes. It logs users in through your application's session guard, by the user model's login field (`email` in the skeleton) and password.

The user menu switches between the light, dark and system themes. The choice is kept in an `appearance` cookie, which the panel reads to render each page in its theme from the start, with no script in `<head>`.

Every response of the panel carries a strict `Content-Security-Policy`: scripts run only with the request's nonce, which the page's own tags carry, and the scripts those load (`'strict-dynamic'`), and nothing is evaluated from a string, so there is no `'unsafe-eval'`. Images, fonts, fetches and frames stay on the panel's origin unless you add sources with `.content_security_policy(..)`. `style-src` allows inline styles, which the toasts and the charts need.

`Panel` has a few options:

| Method | Effect |
|---|---|
| `Panel::new(AdminPolicy::view_panel)` | Lets in the users that the policy method allows. During development, pass `halogen::any_user` to let in every logged-in user. |
| `.path("/backoffice")` | Mounts the panel somewhere other than `/admin`. |
| `.brand_name("Acme")` | Names the panel in the sidebar and the page titles. It defaults to "Admin". |
| `.brand_logo("/logo.svg")`, `.dark_mode_brand_logo("/logo-dark.svg")`, `.brand_logo_height("2rem")` | Shows a logo instead of the brand name in the sidebar and on the login page, another one in dark mode, at a height that defaults to `1.5rem`. The brand name stays the logo's text alternative. |
| `.favicon("/favicon.svg")` | Sets the icon of the panel's browser tabs. |
| `.colors(Colors::new().primary(ThemeColor::new("oklch(0.49 0.24 264)").dark("oklch(0.71 0.17 255)")).primary_foreground(..))` | Replaces the primary color and the color of the text on it, in light and dark mode. A string is the same color in both. |
| `.theme_stylesheet("/css/admin.css")` | Adds a stylesheet after Halogen's, which can override any of the theme's CSS variables under `:root` and `.dark`, such as `--radius` or `--sidebar`. |
| `.without_login()` | Sends guests to your application's own login page, the handler marked `#[laravel::auth::page(login)]`, instead of the panel's. |
| `.without_history_encryption()` | Keeps the panel's pages unencrypted in the browser's history. They are encrypted by default, so that a page's records can't be restored from the history after logging out. Browsers encrypt only over HTTPS or on `localhost`, so turn it off for a panel served over plain HTTP. |
| `.translations("vi", include_str!("../../resources/lang/halogen/vi.json"))` | Adds a locale's messages, or rewords some of Halogen's. The file is a JSON object over the keys of Halogen's `en` catalog, [`crates/halogen/resources/lang/en.json`](crates/halogen/resources/lang/en.json), such as `{ "resources.created": "Đã tạo." }`; a key it leaves out keeps its English message, and a misspelt key fails at boot. A plural message has a form per CLDR category (`key.one`, `key.other`, …), and `layout.direction` sets `<html dir>`. |
| `.locale("vi")` | Shows the panel in a locale whose messages you added. It defaults to `en`, and `<html lang dir>` follows it. |
| `.locale_using(\|request, user\| ..)` | Picks each request's locale, such as from the user's settings or the `Accept-Language` header. A locale without messages, or `None`, falls back to `.locale(..)`, and `vi-VN` takes `vi`'s messages. |
| `.resource(UserResource::new())` | Adds a resource, in the order the sidebar lists them. |
| `.user_menu_items([MenuItem::new("Docs").url("https://example.com/docs").icon(Icon::BookOpen).visible(AdminPolicy::view_docs)])` | Adds links above the user menu's theme choice and logout, each shown to the users whom its ability allows. |
| `.user_name(\|user\| ..)`, `.user_avatar(\|user\| ..)` | Names the logged-in user in the user menu, instead of the model's `name`, and shows an avatar image's URL instead of their initials. |
| `.unsaved_changes_alerts()` | Asks before leaving a create or edit form whose changes aren't saved, by a link or by closing or reloading the tab. |
| `.content_security_policy(\|csp\| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))` | Adds sources to the panel's Content Security Policy, such as the CDN of your users' avatars. `script-src` never takes `'unsafe-eval'` or `'unsafe-inline'`. |
| `.middleware(..)`, `.auth_middleware(..)` | Adds middleware to every panel route, after Halogen's own, or to the routes of logged-in users only, such as `CacheHeaders::new().private().no_store()`. |

## Your first resource

A resource gives a model a list page, a create page and an edit page. Let's manage users:

```shell
laravel make:halogen-resource User --generate
```

The command reads the `User` struct in `src/models/user.rs` and:

- adds `halogen::columns!(User);` below the struct, which binds the model's typed columns to Halogen's builders. Every model with a resource needs this line once.
- writes `UserPolicy` in `src/policies/user.rs`, unless the model has a policy already, and exports it from `src/policies/mod.rs`.
- writes `UserResource` in `src/admin/resources/users.rs`, exports it from `src/admin/resources/mod.rs`, and adds it to the panel in `src/admin/mod.rs`.

With `--generate`, the resource gets a form field, a table column and a filter for each column that Halogen can show, chosen from its Rust type: `String` gets a `TextInput` and a searchable `TextColumn`, `bool` a `Toggle`, an `IconColumn::new(..).boolean()` and a `TernaryFilter`, a `Timestamp` a `DateTimePicker` and a `TextColumn::new(..).date_time()`, and a `*_id` column named after another model, such as `user_id`, a `Select::relationship`, and a `SelectFilter::relationship` through the model's `#[belongs_to]` relation on it when it has one. The password gets a password input that the create page requires, and the remember token is left out. Without `--generate` (`-G`), the form and the table start empty. A text column such as `name` or `title` labels the records unless `--record-title-attribute email` names another, and `--view` authorizes the View page with the policy's own `view` method rather than `update`. Without a model, the command asks for one. It never overwrites a resource unless you pass `--force` (`-F`).

### The policy

A resource's policy needs four methods: `view_any` for the list, `create`, `update` for the edit page and its writes, and `delete`. The generated `UserPolicy` lets every panel user do everything, as the command warns, so narrow it. For example, stop users from deleting themselves:

```rust
pub fn delete(user: &User, record: &User) -> bool {
    user.id != record.id
}
```

A method may also return `laravel::auth::Access`, as in `Access::deny("You can't delete yourself.")`, and the panel shows the message.

### The resource

The generated resource is a starting point to edit. Here is `src/admin/resources/users.rs` with an icon, length limits, a unique email, a minimum password length and a filter on verified users:

```rust
use halogen::Icon;
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};

use crate::models::User;
use crate::policies::UserPolicy;

#[halogen::resource(model = User, policy = UserPolicy, navigation_icon = Icon::Users, record_title_attribute = "name")]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            TextInput::new(User::password)
                .password()
                .required_on(Operation::Create)
                .min_length(8),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::new(User::name).sortable().searchable(),
                TextColumn::new(User::email).sortable().searchable(),
                TextColumn::new(User::created_at).date_time().sortable().toggleable(),
            ))
            .filters([TernaryFilter::new(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
    }
}
```

`#[halogen::resource]` declares `pub struct UserResource` and implements the list, create, edit and delete endpoints for it. Each endpoint checks the policy, and only the table's sortable and searchable columns may be sorted and searched. Writes go through the model's own setters, so your model hooks and events run, and the password field writes through `PasswordHash`, which hashes it. A blank password on the edit page keeps the current one.

The pages send the browser only the attributes they show: the record's route key, its `record_title_attribute`, and the table's columns or the form's fields. Password values are never sent. Attributes your model's serialization skips, such as `#[serde(skip)]` fields, stay out too.

The macro takes these arguments:

| Argument | Default |
|---|---|
| `model`, `policy` | Required. |
| `user` | The panel's user model, `crate::models::User`. |
| `slug` | The plural of the model's name in kebab-case, as in `users` or `blog-posts`. It is the resource's URL segment. |
| `model_label`, `plural_model_label`, `navigation_label` | Derived from the model's name: "user", "users", "Users". |
| `navigation_icon` | None. Any [lucide icon](https://lucide.dev/icons), such as `Icon::Users` or `Icon::ShoppingCart`. |
| `navigation_group` | None. The label of the sidebar group the resource is in, such as `"Shop"`. |
| `navigation_sort` | None. The resource's place in its group, lowest first; the resources without one follow, in the panel's order. |
| `navigation` | `true`. `navigation = false` leaves the resource out of the sidebar; its pages stay. |
| `record_title_attribute` | None. The column that names a record in titles and messages, such as `name`. |
| `without_projection` | Off. Sends the pages whole records, as the model serializes them, rather than only the attributes they show. |

A resource may badge its sidebar item, such as with a count. The badge loads after the page, so counting never holds up a visit:

```rust
async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
    let drafts = Self::query(Post::query(), user).filter(Post::published.eq(false)).count().await?;
    Ok((drafts > 0).then(|| Badge::new(drafts).color(Color::Warning)))
}
```

The panel orders the groups and adds links of its own:

```rust
Panel::new(AdminPolicy::view_panel)
    .navigation_groups([
        NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible(),
        NavigationGroup::new("Blog"),
    ])
    .navigation_item(NavigationItem::new("Reports").url("/reports").group("Shop").visible(AdminPolicy::view_reports))
```

### Relation managers

A relation manager shows a record's related records in a tab under its edit page, such as a user's posts:

```shell
laravel make:halogen-relation-manager User posts --generate
```

The command reads the `posts` relation of `User`, writes `PostsRelationManager` in `src/admin/relation_managers/posts.rs` with a form and a table of `Post`, and adds it to `UserResource`:

```rust
#[halogen::relation_manager(relationship = User::posts, record_title_attribute = "title")]
impl PostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}

// In UserResource:
fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
    managers.add::<PostsRelationManager>()
}
```

The manager's records are the user's posts that `PostResource` gives the panel user, under its `query` scope and its policy, so the panel needs a resource of the related model. The user's own `update` authorizes the tab on the edit page, where a post created through the manager is the user's. On the View page, the managers only show their records. Each tab's table loads when the tab first shows; `managers.add_with::<PostsRelationManager>(RelationManager::eager)` sends it with the page.

The rows offer Edit and Delete, and the header New, unless the manager lists its own: `fn header_actions(actions: HeaderActions) -> HeaderActions` takes `CreateAction`, and for a `#[belongs_to_many]` relation `AttachAction`, and `fn record_actions(actions: RecordActions) -> RecordActions` takes `EditAction`, `DeleteAction` and `DetachAction`. A manager with `foreign_key = Post::reviewer_id` can also `AssociateAction` existing records and `DissociateAction` them, which needs a nullable foreign key. Editing, attaching, detaching, associating and dissociating a record each need the related policy's `update` on it.

## Running the panel

Create your database tables and a user to log in with. The skeleton's seeder creates `test@example.com`, whose password is `password` and whose email is verified:

```shell
laravel migrate
laravel db:seed
laravel dev
```

Visit `http://127.0.0.1:8000/admin`. The panel sends you to its login page; log in as `test@example.com` with `password`, and choose "Users" in the sidebar. You can search, sort and filter the list, create and edit users, and select several users to delete them at once.

To serve the application without Vite, or on another port, run `laravel serve --port 8001` instead of `laravel dev`. The panel's assets come from the crate, so it works without building your frontend.

## Fields, layouts, columns and filters

Every builder takes a typed column, such as `Post::title`, never a string. A field accepts only the column types it can edit, so `Toggle::new(Post::title)` doesn't compile.

### Form fields

| Field | Column types | Modifiers of its own |
|---|---|---|
| `TextInput` | `String`, `Option<String>`, `PasswordHash`, or an integer or a float or an `Option` of one | `email`, `password`, `revealable`, `tel`, `url`, `numeric`, `integer`, `prefix`, `suffix`, `default`, `min_length`, `max_length`, `length`, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `ip`, `json`, `hex_color`, `one_of`, `not_one_of`; on a number column, `min_value`, `max_value`, `step`, `multiple_of`, and `gt`, `gte`, `lt` and `lte`, which compare with another number field |
| `TextInput::virtual_field("password_confirmation")` | None: the form validates it and never writes it | as `TextInput` on a `String` column |
| `Textarea` | `String`, `Option<String>` | `rows`, `autosize`, `default`, `min_length`, `max_length`, `length`, `regex`, and the text rules of `TextInput` |
| `Select` | Any column a form can write: text, numbers, `bool`, or a list such as `Json<Vec<String>>`, where it chooses several options | `options`, `option_groups`, `disable_option_when`, `options_from`, `default`, `searchable`; on a column of a type that implements `halogen::HasOptions`, `enum_options`; on a list column, `min_items` and `max_items`; on a `bool` column, `boolean` |
| `Select::relationship(Post::user_id, User::name)` | A foreign key column. The second column labels the options and is searched. | `searchable`, `modify_query(\|query, user: &User\| ..)`, `searchable_columns([User::name, User::email])`, `option_label(\|user: &User\| ..)`, `preload`; on a relationship to the form's own model, `ignore_record` |
| `Select::belongs_to_many(Post::tags, Tag::name)` | None: a `#[belongs_to_many]` relation, which the save `sync`s to the chosen records in its transaction | as `Select::relationship` |
| `CheckboxList` | A list column, such as `Json<Vec<String>>`, where it checks several options | `options`, `enum_options`, `default`, `columns`, `bulk_toggleable` |
| `CheckboxList::belongs_to_many(Post::tags, Tag::name)` | As `Select::belongs_to_many`, with a checkbox for each related record | `columns`, `bulk_toggleable` |
| `Radio` | Any column a form can write, except a list | `options`, `enum_options`, `descriptions`, `default`, `inline`; on a `bool` column, `boolean` |
| `Toggle` | `bool` | `default`, `on_icon`, `off_icon`, `on_color`, `off_color`, `inline` |
| `Checkbox` | `bool` | `default`, `accepted`, `declined` |
| `DateTimePicker` | `Timestamp` or `civil::Date`, or an `Option` of one | `without_time`, `default`, `min_date`, `max_date`, and `after`, `after_or_equal`, `before` and `before_or_equal`, which compare with another date field |
| `DatePicker` | As `DateTimePicker`, which it is: `DatePicker::new(col)` is `DateTimePicker::new(col).without_time()` | As `DateTimePicker` |
| `Hidden` | Any column a form can write | `default` |
| `FileUpload` | A file's path, a `String`, or a list of them such as `Json<Vec<String>>`, where it takes several files, or an `Option` of one | `disk("public")`, `directory("covers")`, `visibility(FileVisibility::Private)`, `image`, `accepted_file_types(["application/pdf"])`, `max_size_kb(2048)`; on a list column, `reorderable` |
| `RichEditor` | HTML in a `String` or `Option<String>`, or TipTap JSON in a `Json<Value>` or `Option<Json<Value>>` | `toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic]])`, `disable_toolbar_buttons`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_visibility`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` |
| `MarkdownEditor` | `String`, `Option<String>` | `toolbar_buttons(&[&[MarkdownEditorTool::Bold, MarkdownEditorTool::Link]])`, `disable_toolbar_buttons`, `default`, and the text rules of `TextInput` |

Every field also has `label`, `required`, `required_on(Operation::Create)`, `unique`, `hidden_on(Operation::Edit)`, `placeholder`, `helper_text`, `column_span(2)`, `column_span_full` and `rule(Rule::..)`. A field that is hidden on a page is neither validated nor written there.

Every field also has rules that read other fields, each taking a typed column: `confirmed()`, which compares `password` with a `password_confirmation` field, `same(User::email)`, `required_if(Post::status, Status::Published)`, `prohibited`, `prohibited_if`, `prohibited_unless` and `prohibits`. `required_if` is `required_when(field(Post::status).eq(..))`, so the browser checks it too. `unique_where(|rule| rule.filter(Post::team_id.eq(team)))` checks uniqueness among the rows that the condition keeps, on laravel-rust's `Unique` builder. `validation_attribute("post title")` names the field in its messages, and `validation_message(RuleKind::Unique, "Another post has this :attribute.")` replaces the message of one kind of its rules. A column that is neither an `Option` nor `#[default]` needs a field that the create page requires, or that has a `default`; Halogen checks this when the panel boots, and fails the boot with the field's name otherwise. Validation runs on the server with Laravel for Rust's validator; `required`, the length limits, `regex`, `alpha`, `alpha_num`, `alpha_dash`, `uuid`, `hex_color`, a `multiple_of`'s step and the input types are also checked in the browser.

A `TextInput` on a number column, such as `TextInput::new(Post::views).min_value(0)`, asks for a number and checks for one, a whole one on an integer column; its bounds and step are written in the column's number type. On a `PasswordHash` column it is masked and starts blank, and `password().revealable()` adds a button that shows what was typed. `revealable` needs `password()`, and the number modifiers a number column, or the code doesn't compile.

A relationship select's `modify_query` narrows both the options and what a write may choose, so `modify_query(|query, user: &User| query.filter(User::team_id.eq(user.team_id)))` keeps each user to their team. `ignore_record` leaves the record being edited out, as a category can't be its own parent. `enum_options()` offers each value of an enum that derives `halogen::HasLabel` and `halogen::HasOptions`, labelled by its `#[label("..")]` or its name in sentence case, and the form writes it from its serde name.

A `FileUpload` uploads each file as the user picks it, to `POST {panel}/uploads`, which validates it with the field's rules and keeps it on the default disk for a day. The form submits the upload's token, bound to the session, in the file's place, and the save copies the file to the field's disk and directory in its transaction, then deletes the upload and any file the record no longer holds once it commits. A save takes only those tokens, `null`, and the paths the record already holds: another record's path, or a forged token, is a `422`. The edit and View pages preview the files, a private disk's through signed URLs that last 30 minutes. Only the disk named `public` is public unless `visibility` says otherwise.

A `RichEditor`'s content is sanitized on the server against the toolbar's tags and attributes before it is stored, whatever the browser sends, so a `<script>`, an `onerror` attribute or a `javascript:` link never reaches the database. Its images upload as a `FileUpload`'s files do: the content holds each image's path in `data-id`, the save rejects an ID that is neither an upload of the field nor an image the record already holds, and deletes the images the content no longer holds.

A `MarkdownEditor` stores the Markdown as written, which may hold raw HTML, and sanitizes it only where it renders it: its preview renders it with marked and sanitizes the HTML with DOMPurify. Sanitize it wherever your app renders it too.

A `Hidden` field's value comes from the browser like any other input, so a user can change it. Don't use it for what users may not choose, such as the author of a post: check that with `rules`.

A form can also show values it doesn't write, with an entry from `halogen::entries`: `TextEntry::new(Post::created_at)` shows the record's value of a column, and `TextEntry::state("word_count", |post: &Post| ..)` what a closure computes from the record. Entries are never validated or written, and have `label`, `hidden_on`, `placeholder`, `helper_text`, `column_span` and `column_span_full`.

A resource may add rules that need the acting user or the record, with a `rules` function next to `form` and `table`:

```rust
fn rules(user: &User, record: Option<&Post>) -> Rules {
    Rules::new().field("user_id", [Rule::one_of([user.id.to_string()])])
}
```

### Layouts and conditions

`Section`, `Grid`, `Tabs` and `Wizard` arrange the components they hold. A layout writes nothing itself: its fields are validated and written as the form's.

```rust
form.components((
    TextInput::new(Post::title).required(),
    Grid::new().columns(2).schema((
        Select::new(Post::status).options(STATUSES).default("draft"),
        Select::new(Post::tags).options(TAGS).searchable(),
    )),
    Section::new("Publishing")
        .description("When readers see the post.")
        .collapsible()
        .schema((
            Toggle::new(Post::published),
            DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true()),
        )),
))
```

`Section` also has `collapsed` and `column_span`, and `Grid` has `column_span`.

`Tabs` show one tab's components at a time, beside the list of tabs with `vertical()`. The open tab is kept in the `?tab=` query string, by the slug of its label, and a tab whose fields fail to save shows how many errors they have:

```rust
Tabs::new()
    .tab(Tab::new("Profile").icon(Icon::User).schema((TextInput::new(User::name).required(),)))
    .tab(Tab::new("Recovery").icon(Icon::KeyRound).schema((TextInput::new(User::recovery_code).password(),)))
```

A `Wizard` asks for one step at a time, kept in the `?step=` query string, and submits on its last step. "Next" sends the step's fields to the form's own `store` or `update` route, a resource's or a relation manager's, as a [Precognition](https://laravel.com/docs/precognition) request: the server authorizes it as the save, by the policy and the fields' `editable_by`, validates only those fields and decodes their values as the save would, and stops before it writes, answering `204` or `422` with the errors. Precognition requests are throttled to 60 a minute per user.

```rust
Wizard::new()
    .step(Step::new("Post").description("Which post the comment is on.").schema((
        Select::relationship(Comment::post_id, Post::title).required(),
    )))
    .step(Step::new("Comment").schema((Textarea::new(Comment::body).required(),)))
```

Every field also has `visible_when`, `hidden_when`, `required_when` and `disabled_when`. Each takes a condition on the form's values, built with `halogen::form::field`: `field(Post::published).is_true()`, `field(Post::status).eq("review")`, `field(Post::status).is_in(["draft", "review"])` or `field(Post::body).filled()`, combined with `and` and `or`. The browser evaluates the conditions as the user edits the form, without a request, and the server evaluates them again when it validates: a field that a condition hides or disables is neither validated nor written. A cycle of conditions fails when the panel boots.

### Table columns

| Column | Column types | Modifiers of its own |
|---|---|---|
| `TextColumn` | Any | `searchable` (text columns only), `limit`, `copyable`, `badge`, `color`, `colors([(Status::Draft, Color::Gray)])`, `labels([("review", "In review")])`, `prefix`, `suffix`, `placeholder`, `default`, `description(Post::slug)`, `icon`, `wrap`, `line_clamp`, `tooltip` |
| `TextColumn` | An integer or a float, or an `Option` of one | also `numeric(2)`, `money("EUR")` |
| `TextColumn` | `Timestamp`, `civil::Date`, or an `Option` of one | also `date`, `date_time`, `time`, `since` |
| `TextColumn` | A list such as `Json<Vec<String>>` | also `list`, `limit_list(3)` |
| `TextColumn::computed("word_count", \|post: &Post\| ..)` | What the closure returns | as `TextColumn`, and `sortable_by([Post::body])` rather than `sortable` and `searchable` |
| `IconColumn` | Any | `icons([(Status::Draft, Icon::Pencil)])`, `colors` |
| `IconColumn` | `bool` | also `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageColumn` | An image's URL, a `String`, or a list of them such as `Json<Vec<String>>`, or an `Option` of one | `alt("Cover")` or `decorative()`, which it needs; `circular`, `size(32)`, `default_url`; `disk("local")` and `visibility`, when the column holds paths on a disk, such as a `FileUpload`'s; on a list, `stacked`, `limit(3)` |

Every column also has `label`, `sortable`, `toggleable`, which lets users hide it, `toggleable_hidden_by_default`, `alignment(Alignment::End)`, `width("8rem")`, `visible_from(Breakpoint::Md)`, `header_tooltip`, `hidden` and `visible_when`. `colors`, `icons` and `labels` take values of the column's own type, such as `(true, Color::Success)` on a `bool` column, and a later pair for the same value wins; a type that implements `halogen::HasOptions` gives its labels with `Status::options()`. A `TextColumn` shows a timestamp as it is stored until `date_time` or one of its siblings formats it in the viewer's locale and time zone, and a number until `numeric` or `money` does, aligned at the end. The browser remembers which columns each user hid, per panel and resource. `halogen::Color` is one of `Primary`, `Gray`, `Success`, `Warning`, `Danger` and `Info`.

An `ImageColumn` compiles only once `alt` describes its images or `decorative` says that they add nothing the row doesn't say, so every image has a text alternative.

`visible_when(PostPolicy::view_cost)` shows a column only to the users whom a policy method allows, and `hidden()` to nobody. A column the user may not see leaves the page: the schema, the records and the table's search, sorts and filters on its column.

### Filters and pagination

| Filter | Column types | Modifiers of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value, any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` can write | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::user, User::name)` | A relation, named `filter[user]`, and a text column of its related model | as `SelectFilter`, and `preload`: a searchable one searches the related records on the server as the user types |
| `DateFilter` | `Timestamp`, `civil::Date`, or an `Option` of one | none: it keeps the records from one day, until another, or both, as `filter[created_at]=2026-01-01..2026-01-31` |
| `QueryFilter::new("mine")` | None: the resource's `#[filter("mine")]` method | `toggle`, `default()` |

Every filter also has `name`, the key it reads as `filter[name]` in the URL, and `label`. A filter's `default` filters the list while its URL sets no filter, as when it first opens. Up to three filters show above the table, and more in a Filters popover, unless `.filters_layout(FiltersLayout::AboveContent)` or `FiltersLayout::Dropdown` says where. Each active filter shows a chip that removes it, beside a Reset.

`.tabs([Tab::new("all"), Tab::new("published").filter(Post::published, true).badge_count()])` puts tabs above the list, read from `?tab=`; the first is open without one, and `badge_count` counts a tab's records in a table that pages by number. `.empty_state_heading(..)`, `.empty_state_description(..)` and `.empty_state_icon(..)` set what a list without records says beside its create button, and a search or filter that matches nothing offers a Reset instead. `.poll(Duration::from_secs(30))` reloads the records while the list is open, keeping the selection. The browser remembers each list's last search, filters, tab and page, which a visit back to the list without them, such as from the sidebar or after a save, returns to.

Tables page by number, with a total, and offer 10, 25, 50 or 100 rows per page. Call `.cursor_paginate()` on the table for previous and next pages only, which stay fast on large tables and never count the rows. In a cursor-paginated table, make only columns that never hold `NULL` sortable.

A list with searchable columns has a search box over them, and a list without any has none. The search splits into words, and a record matches when each word, or each `"quoted phrase"`, is in one of those columns, so "rust release" finds "Release notes for Rust"; `.split_search_terms(false)` on the table searches for the whole text instead. `.searchable((Post::id, Post::slug))` on the table searches more columns, shown or not: a text column for the words it contains, and any other column for a word that decodes as its type and equals its value, such as a post's ID. Every list has a bulk delete that checks the policy's `delete` for each selected record.

## What Halogen doesn't do yet

These limits are known, and each has a planned phase in the [roadmap](docs/roadmap/README.md):

- **Fields, columns and filters** are the ones listed above. Rich text and Markdown editors, repeaters, more relationship inputs, and options that depend on another field are planned. A column of your own type works with the fields that write any column, such as `Select`, once you implement `halogen::form::FormValue` for it.
- **No custom React components.** The bundle is prebuilt and embedded, so you can't add your own field, column or page components, nor change the theme beyond the bundle's light and dark modes. The schema is open to plugin components, but the plugin API isn't there yet.
- **No custom actions or modals.** Rows can be edited and deleted, and lists bulk-deleted; custom row and bulk actions are planned.
- **Relation managers run their built-in actions only.** Custom row actions on a manager's records are planned.
- **The dashboard is empty.** Widgets, global search and notifications are planned.
- **One panel per application, for one user model,** behind your session guard. The panel's login page covers login and logout only; password reset, profiles and MFA are planned, and until then you can use `.without_login()` with your application's own login page.
- **Labels are English** and derived from your model and column names, unless you set them with `label` and the macro's label arguments.

## Versioning

Halogen will follow [Semantic Versioning](https://semver.org) from its first release: before 1.0, a minor release may break your code, and a patch release doesn't. Nothing is published before that release, and its version is set when it happens.

**Laravel for Rust.** Halogen depends on `laravel-rust` with a caret requirement, `0.2.0`, so it works with every 0.2 release from 0.2.0 on, and Cargo resolves the same `laravel-rust` for your application and for Halogen. CI tests the minimum version, the latest release and the framework's `0.x` branch. A new minor release of Laravel for Rust, 0.3, needs a new Halogen minor release.

**The schema.** The JSON that the builders produce carries a version, `v`, on every resource. It is `1` today, and `halogen-schema` refuses to read any other version. `v` changes only when the shape of the schema breaks, not with every Halogen release. The React bundle ships inside the `halogen` crate, so the two always match in your application; `v` matters for renderers released on their own, such as `@halogenhq/react` on npm. The schema freezes at `v1` for Halogen 1.0, so that plugin components keep working across later major releases.

The three crates, `halogen`, `halogen-macros` and `halogen-schema`, will be released together with the same version. Depend on `halogen` only. The [version support policy](docs/version-support-policy.md) says which versions get bug and security fixes, [`SECURITY.md`](SECURITY.md) how to report a vulnerability, and the [security guide](docs/security.md) what the panel protects by default.

## Contributing

The repository is a Cargo workspace:

- `crates/halogen-schema`: the versioned serde types of the schema, and their TypeScript generation.
- `crates/halogen-macros`: `#[halogen::resource]`.
- `crates/halogen`: the panel, the builders, the handlers and middleware, and the embedded bundle in `dist/`, which is committed.
- `packages/react`: `@halogenhq/react`, the React renderer, which builds into `crates/halogen/dist`.
- `examples/demo`: The Forge, the reference app, a software magazine whose newsroom, events and audience use every feature where the domain needs it. The feature and end-to-end tests run against it. Its [README](examples/demo/README.md) has the seeded logins, the layout and the coverage map, which a change that adds, moves or removes a feature updates.
- `docs/roadmap`: the roadmap, the specification of each phase, and the decisions behind them.
- `docs/spike`: the records of the spikes that settled a design, such as the typed write path.

Rust work needs only Rust and PostgreSQL. The demo's tests read `DATABASE_URL` and create their own database per test:

```shell
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

To try a change in the browser, [serve The Forge](examples/demo/README.md#serving-the-app) after `migrate:fresh --seed`, and log in as `test@example.com`, the admin, or as the staff member of another role. Its end-to-end scenarios run on that seed in any order.

Node is needed only to change `packages/react`. Rebuild the bundle and commit `crates/halogen/dist` with your change, since CI fails when they drift apart:

```shell
cd packages/react
npm ci
npm run types:check
npm run check
npm run build
```

When you change the schema types, `cargo test -p halogen-schema` regenerates `packages/react/src/types/schema.gen.ts`.

Name things as [Filament](https://filamentphp.com/docs) does, in Rust's form: `TextInput::new(Post::title).max_length(255)`, not `make` or strings. [`AGENTS.md`](AGENTS.md) and [`docs/roadmap/decisions.md`](docs/roadmap/decisions.md) record the conventions and the decisions behind them. Keep each commit to one logical change, with an imperative subject line.

## License

Halogen is open-source software licensed under the [MIT license](LICENSE.md).
