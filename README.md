# The Forge, Halogen's reference app

The Forge is an independent software magazine and its community. Editors commission, review and publish articles; moderators run the comments, the meetups and the newsletter's audience; admins pay the writers. Every Halogen builder, option, page, widget and test helper sits where this domain needs it, and the coverage map below names each one's place and why it belongs there.

It is a [Laravel for Rust](https://laravel.com/rust) host app that mounts `halogen::Panel` at `/admin`, and the app that the feature and E2E tests run against. It was created from the Laravel for Rust skeleton (MIT, see `LICENSE.md`), with the Vite frontend removed so that it runs without Node: its own components are a plain ES module, `public/build/halogen-extensions.js`.

## The domain

Staff are users with a `role`. Every staff member is a persona of the magazine, and a denial comes from their role or from a rule on the record.

| Role | Who | Abilities that differ from an editor's |
|---|---|---|
| `Admin` | Editor-in-chief, publisher | Everything. Only admins see and set writers' fees, edit another admin, invite staff, delete staff and regenerate a staff member's API token. |
| `Editor` | Section editors | Every post, the taxonomy, issues and settings. Publish, feature, choose reviewers. |
| `Author` | Staff writers | Their own posts and their own staff record. They can't change a published post, feature one or choose its reviewer, curate tags, or see subscribers. |
| `Contributor` | Freelance writers | As an author, and also: no View page of any post (its licensed cover stays private), no list of categories or tags, and an editor publishes their posts. |
| `Moderator` | Community managers | Comments, meetups, venues and subscribers. They write no posts and have no staff list. They edit a meetup's logistics but not its agenda, which is the editors' programme. |
| `Viewer` | Board members, analysts | Read everything but subscribers; write nothing. |

Nobody deletes themselves, a published post must be unpublished before it is deleted, and a confirmed agenda slot can't be removed, only rescheduled, so neither can its meetup. Who may publish a post or choose its reviewer is checked in the post's model hooks, so a form, an action and a relation manager are held to the same rule.

The panel, "The Forge", opens on the dashboard, then:

- **Newsroom:** Posts, Comments (with the pending count), Categories and the Calendar. Tags are managed from a post.
- **Events:** Meetups and Venues. The meetup form writes its agenda items.
- **Audience:** Subscribers and the newsletter's Issues.
- **Administration:** Staff, Redirects, Settings, Check a link, and Analytics and Search Console, external links. The Redirects plugin adds Redirects, Check a link and Search Console.

## Logins

`migrate:fresh --seed` creates one staff member per role. They all log in with `password`.

| Email | Name | Role | Language |
|---|---|---|---|
| `test@example.com` | Linh Tran | Admin | English |
| `editor@example.com` | Minh Nguyen | Editor | Vietnamese |
| `author@example.com` | An Pham | Author | English |
| `contributor@example.com` | Bao Le | Contributor | Vietnamese |
| `moderator@example.com` | Chi Vo | Moderator | Vietnamese |
| `viewer@example.com` | Dung Hoang | Viewer | English |
| `invited@example.com` | Hai Do | Author, invited, whose email isn't verified | English |

The seed is deterministic: fixed rows, with dates at fixed offsets from the day it runs. It holds the sections and their subsections (News › Releases and Industry, Tutorials › Databases and Web, Opinion), the editors' beats, the tags, 60 posts across the writers (half of them published, some with licensed covers, one syndicated), 150 comments (40 pending, 100 approved and 10 spam), four venues, eight meetups (five past and three upcoming, one online and one paid) with their programmes and speakers, 500 subscribers, six issues of the newsletter, the publication's settings, and the old links of three retitled posts and of the website's old feed.

## Layout

- `src/models/`: the models, their enums, factories and policies. `src/policies/admin.rs` holds `AdminPolicy`: who enters the panel, reads Analytics and the style guide, and sees and changes the settings.
- `src/admin/mod.rs`: the panel.
  - `resources/`: one resource per model, and `relation_managers/` for Staff → Posts and Reviews, Post → Tags and Venue → Meetups.
  - `actions/`: the record, bulk and page actions, such as `Publish`, `ChangeAuthor` and `AddSpeakers`.
  - `pages/`: the Settings page and the Calendar, a custom page.
  - `components/`: the venue's map picker, column and entry.
  - `dashboard.rs` and `widgets/`: the dashboard, its filters and every widget, including those above and below a resource's pages.
  - `profile.rs`: the profile page.
  - `plugins/redirects/`: the Redirects plugin, with its config section, resource, page, render hook and the listener that keeps a renamed post's old link.
- `src/listeners.rs` and `src/jobs.rs`: the audit log that each write commits with, and `ReindexPost`.
- `database/`: the squashed migrations and the seeders, one per desk (`staff.rs`, `newsroom.rs`, `events.rs`, `audience.rs`), with their media.
- `public/`: the theme (`css/admin.css`), the logos, the staff's portraits, the asset module and the Redirects plugin's (`build/redirects.js`).
- `resources/lang/halogen/vi.json`: the panel's Vietnamese.
- `tests/`: the feature tests, one crate per domain area: `posts`, `comments`, `taxonomy`, `events`, `audience`, `staff`, `pages` (the dashboard, Settings and the Calendar) and `panel` (login, the shell, navigation, notifications, i18n and routes), sharing `tests/support`. `tests/install.rs` runs `halogen:install` on the skeleton in `tests/fixtures`.
- `e2e/`: the browser scenarios, which drive the served app with headless Chromium.

## Running the tests

The feature tests need Postgres. `DATABASE_URL` is read from the environment, and each test gets its own copy of the database:

```sh
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo
cargo test -p halogen-demo
```

## Serving the app

```sh
cp examples/demo/.env.example examples/demo/.env
cd examples/demo
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Log in at `http://127.0.0.1:8001/admin` with one of the logins above.

## Running the E2E scenarios

`e2e/` is a [Playwright](https://playwright.dev) package. Each `*.spec.ts` says at its top what it covers and what it changes, and `support.ts` holds what they share: the seeded logins, a name unique to each test for the records it creates, axe-core, which fails a page on any serious or critical WCAG 2.2 AA violation, and a check that fails a test on any console error, uncaught exception or request to a Vite dev server that the test doesn't expect.

The scenarios run one at a time on a single `migrate:fresh --seed`, with no SQL file. A scenario reads the seed's records, creates what it changes under its own names and counts relative to what it read, so the set passes in any order. Playwright builds nothing: build the demo, give it an `.env` with an `APP_KEY` (see above) and point `DATABASE_URL` at a database the scenarios may wipe. The config then runs `migrate:fresh --seed` and serves the demo on port 8001, or on `E2E_PORT`, with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL and its stderr in `SERVER_LOG`, where the `log` mailer writes the links that `auth-pages.spec.ts` follows:

```sh
cargo build -p halogen-demo
cd examples/demo/e2e
npm ci
npx playwright install chromium
npx playwright test                    # every scenario
npx playwright test reactivity         # one of them
E2E_PORT=8002 npx playwright test      # on another port
```

`BASE_URL` points the scenarios at a demo that is already running instead, freshly seeded and with its stderr in `SERVER_LOG`. CI runs every scenario against Postgres on each change (`.github/workflows/tests.yml`), and keeps the traces of those that fail.

| Scenario | Covers |
|---|---|
| `posts-table.spec.ts` | The posts table: the first load's size budget, pagination, search, sort, filters, selection, a viewer's row and a bulk delete of its own drafts. |
| `reactivity.spec.ts`, `dependent-options.spec.ts`, `responsive-grid.spec.ts` | The post form's conditions, its subcategory that follows the category, and its grid on both sides of `md`. |
| `field-behaviour.spec.ts` | A category's slug that follows its name, and a syndicated post's disabled canonical URL. |
| `list-visits.spec.ts` | The posts list's partial reloads, prefetch and cache tags. |
| `action-modals.spec.ts` | Publish and Change author on a post, and the focus after each modal. |
| `relation-managers.spec.ts` | Staff → Posts and Reviews, and Post → Tags. |
| `rich-editor.spec.ts`, `markdown-editor.spec.ts` | A post's content and a comment's body. |
| `custom-components.spec.ts` | The Calendar page, the venue's map picker, column and entry, and the Redirects plugin's render hook. |
| `passwords.spec.ts`, `conflict-merge.spec.ts` | The Staff form's password and two sessions saving one staff member. |
| `tabs-and-wizard.spec.ts` | The Staff form's vertical tabs and the Issue wizard over Precognition. |
| `list-states.spec.ts` | The comments queue: tabs and badges, the remembered list query, spam approved, the post filter and the poll. |
| `table-defaults.spec.ts` | Create another, default sorts and prefetch on Comments, Issues and Posts. |
| `locale.spec.ts` | A Vietnamese browser and the editor's language. |
| `panel-shell.spec.ts` | The first paint's theme, leaving a dirty form and an expired CSRF token. |
| `accessibility.spec.ts` | axe in light and dark mode on the login, posts, comments, venue and subscriber View pages, Settings, the Calendar and each step of the Issue wizard, and the focus after visits, saves, dialogs and deletes. |
| `auth-pages.spec.ts` | Password reset, email verification and the profile, for a new staff member. |
| `dashboard.spec.ts` | The dashboard's widgets, filters and who sees which, and the posts' weekly chart. |
| `database-notifications.spec.ts` | The bell and its drawer, for a contributor whose drafts an editor publishes. |
| `import-export.spec.ts` | A partner's feed imported into Posts through the list's dialog, and the subscribers' queued workbook linked from its notification. |
| `csp.spec.ts` | The panel's strict script CSP through the dashboard, the lists, the rich and Markdown editors, the Calendar, the map, the Issue wizard and Settings. |

## Coverage map

Every row names one place and why it belongs there. This is the living copy of the map in the P43 spec (`docs/roadmap/phases/p43-reference-demo-app.md`), updated with what was built: a change that adds, moves or removes a feature updates its row in the same commit.

### Panel (`src/admin/mod.rs`)

| Feature | Place | Why there |
|---|---|---|
| `Panel::new(AdminPolicy::view_panel)`, `email_verification()` | The panel | Staff enter once their email is verified; the seeded invitee waits on the prompt. |
| `brand_name`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `favicon` | The panel | "The Forge" wordmark in both themes; the name titles pages and is the logo's text alternative. |
| `colors` | The panel | The magazine's blue, at today's checked 4.5:1 contrast. |
| `theme_stylesheet("/css/admin.css")` | The panel | The magazine's tighter `--radius` and ink `--sidebar`. |
| `database_transactions()` | The panel | Each write commits with its audit entry; Subscribers opt out. |
| `navigation_groups`, `NavigationGroup::icon`, `collapsible` | Newsroom, Events, Audience, Administration | The four desks of the magazine. |
| `navigation_item`, `NavigationItem::url`, `icon`, `group`, `visible` | "Analytics" in Administration, `visible(AdminPolicy::view_analytics)` | Editors and admins read traffic in an external tool. |
| `user_menu_items`, `MenuItem::visible` | "Style guide", `visible(AdminPolicy::view_style_guide)` | Writers (authors, contributors, editors) follow the house style. |
| `user_name`, `user_avatar` | The panel | The name with the role's label; the avatar from `User::avatar` on the `public` disk. |
| `unsaved_changes_alerts()` | The panel | Posts and issues are long forms. |
| `middleware`, `auth_middleware` | `CacheHeaders` as today | Revalidate panel pages; never store a logged-in user's. |
| `translations("vi", ..)`, `locale_using` | The panel | A Hanoi newsroom: the user's `locale`, else the browser's `Accept-Language`. |
| `dashboard`, `resource`, `page`, `custom_page`, `profile`, `database_notifications`, `asset_module` | The panel | Every page below; the asset module `/build/halogen-extensions.js`. |
| The boot check, `halogen::testing::assert_panel_boots` | The panel, in `tests/panel/boot_check.rs`, which runs the `panel_boots` test that `halogen:install` writes | Each resource, page and relationship the magazine adds is checked by `cargo test` before a deploy boots it: slugs, labels, related models' resources and what each resource's `new` finds. |
| The strict script Content Security Policy, with a nonce on each response | Every panel response; `e2e/csp.spec.ts` fails on any violation | The panel runs only its own scripts. `style-src` keeps `'unsafe-inline'`, as T36.3 measured: the chart's and the rich editor's styles and sonner's stylesheet are injected. |
| `path`, `locale`, `without_login` | P16's second panel, the contributors' portal at `/write`, Vietnamese only, through the host's own login page | One panel can't show a second path, a fixed locale and its own login at once. |

### Resources (`#[halogen::resource]`)

| Feature | Place | Why there |
|---|---|---|
| `model`, `policy`, `record_title_attribute`, `navigation_icon` | Every resource | |
| `slug`, `model_label`, `plural_model_label`, `navigation_label` | Staff: `slug = "staff"`, "staff member", "staff", "Staff" | Users of the panel are the magazine's staff. |
| `navigation_group`, `navigation_sort` | Newsroom resources | Posts, then the moderation queue, then the taxonomy. |
| `navigation = false` | Tags, AgendaItems | Tags are curated from a post, agenda items written by the meetup form. |
| `view = true` with an infolist | Posts, Venues, Subscribers | A published post read by colleagues; a venue's logistics; a subscriber looked up by support. |
| `view = true` without an infolist | Staff | A colleague's profile is the read-only form. |
| `version = Post::lock_version` | Posts | Writer and editor co-edit a post; a counter survives same-second saves. |
| `updated_at` version token (the default) | Staff and the rest | The default needs no column. |
| `database_transactions = false` | Subscribers | `after_create` sends the double opt-in mail, which must not wait on a transaction. Its signed link (`ValidateSignature`) confirms the subscription once. |
| `query` | Posts, Staff | Authors and contributors reach only their own posts and their own staff record. |
| `navigation_badge` | Comments | The count of pending comments, `Color::Warning`. |
| `before_create` | Posts | A writer holds at most 20 drafts. |
| `before_save` | Posts | Authors can't change a published post. |
| `after_create`, `after_save` | Posts | The hook-derived slug must be unique; a save dispatches `ReindexPost`. |
| `#[filter]` with `QueryFilter` | Posts `mine`; Meetups `upcoming` | A writer's own posts; organisers plan ahead. |
| `rules` | Posts | A new post's author is its creator. |
| `infolist`, `record_actions`, `toolbar_actions`, `relation_managers` | See the sections below | |

### Form fields

| Feature | Place | Why there |
|---|---|---|
| `TextInput` text, `max_length`, `autofocus` | Post `title` | The first thing a writer types. |
| `email`, `unique` | Staff `email`, Subscriber `email`, Comment `author_email`, Settings `contact_email` | |
| `password`, `revealable`, `required_on(Operation::Create)`, `min_length`, `confirmed`, `TextInput::virtual_field("password_confirmation")` | Staff, Security tab | A staff password, typed twice. |
| `password` on a `#[serde(skip)]` `String` | Meetup `stream_key` | The RTMP key is written, never sent back to the browser, and masked in write events. |
| `tel` | Venue `phone` | |
| `url`, `rule(Rule::starts_with(["https://"]))`, `validation_attribute("stream address")` | Meetup `stream_url` | Streams are HTTPS links. |
| `url`, `prefix_icon(Icon::Globe)` | Venue `website` | |
| `suffix_icon(Icon::Mail)`, `placeholder` | Subscriber `email` | |
| `integer` and `length(6)` on a `String` | Venue `postal_code` | Vietnamese postcodes are six digits. |
| `alpha`, `length(2)`, `one_of(["VN", "SG", "TH"])` | Venue `country_code` | The Forge runs meetups in three countries. |
| `alpha_num` | Tag `handle` | Hashtags have no dashes. |
| `alpha_dash`, `prefix("github.com/")` | Speaker `github` | GitHub user names. |
| `regex`, `not_one_of(["feed", "search", "admin"])`, `prefix("/categories/")` | Category `slug` | URL-safe and clear of the website's reserved paths. |
| `ip`, `read_only` | Comment `ip_address` | The website records it; moderators read it. |
| `json` | Settings `structured_data` (a `Textarea`) | The website embeds the publisher's JSON-LD. |
| `TextInput` on numbers: `min_value`, `max_value`, `suffix` | Post `reading_time` ("min") | |
| `step`, `multiple_of`, `suffix("₫")`, `min_value` | Meetup `price` | VND prices in thousands. |
| `lte` | Meetup `reserved_seats`, `lte(Meetup::capacity)` | Sponsors' seats fit the room. |
| `disabled_on(Operation::Edit)` | Issue `number` | An issue keeps its number. |
| `Textarea`, `rows`, `autosize`, `max_length`, `required_if(Post::stage, Stage::Ready)` | Post `excerpt` | A post ready to publish needs its teaser. |
| `Textarea` | Staff `bio` | |
| `Select::options`, `multiple`, `searchable`, `min_items`, `max_items`, `default` | Meetup `languages` | One to three of many languages. |
| `option_groups`, `disable_option_when` | Meetup `level` | Masterclasses are by invitation: shown, not chosen. |
| `enum_options` | Post `stage`, Staff `role` | |
| `boolean` | Meetup `paid` ("Entry") | |
| `options_from` | Post `subcategory_id`, from `category_id` | A subcategory is a child of the chosen category. |
| `Select::relationship`, `hidden_on(Operation::Edit)`, `default_for` | Post `user_id` ("Author") | The author is set once, and a new post starts with its writer as the author. |
| `modify_query`, `searchable_columns`, `option_label`, `editable_by` | Post `reviewer_id` | Verified staff only, found by name or email, shown with their email; editors choose. |
| `preload`, `ignore_record` | Category `parent_id` | Few categories; none is its own parent. |
| `preload`, `option_label` | Meetup `venue_id` | Few venues, named with their city. |
| `searchable` on a relationship | Comment `post_id` | Thousands of posts. |
| `Select::belongs_to_many` | Post `tags` | Synced in the save's transaction. |
| `CheckboxList::enum_options`, `columns`, `bulk_toggleable` | Meetup `audiences` | |
| `CheckboxList::options` | Subscriber `interests` | The newsletter's editions. |
| `CheckboxList::belongs_to_many` | Staff `categories` ("Beats") | An editor's few sections. |
| `Radio::enum_options`, `descriptions`, `inline`, `default` | Post `visibility` | Three choices, each explained. |
| `Radio::options` | Subscriber `locale` | Two languages. |
| `Radio::boolean` | Post `comments_enabled` | |
| `Toggle`, `on_icon`, `off_icon`, `on_color`, `editable_by` | Post `published` and `published_at`, `editable_by(PostPolicy::publish_posts)` | A contributor sees whether and when their post is out; an editor publishes it. |
| `Toggle::inline`, `default` | Meetup `online`, `inline(false)`, `default(false)` | Its conditions read the default on the create page. |
| `Checkbox`, `visible_to` | Post `featured`, `visible_to(PostPolicy::feature)` | Editors feature. |
| `Checkbox::accepted` | Post `cover_licensed`, `visible_when(field(Post::cover).filled())` | Nobody uploads a cover without the rights to it. |
| `DateTimePicker`, `min_date` | Post `published_at`, `min_date(FOUNDED_ON)` | Back-dated imports can't predate the magazine. |
| `timezone`, `without_seconds`, `prefix_icon` | Meetup `starts_at`, `timezone("Asia/Ho_Chi_Minh")` | Meetups run on Hanoi time, whatever the organiser's browser. |
| `after` | Meetup `ends_at`, `after(Meetup::starts_at)` | |
| `before_or_equal` | Meetup `registration_closes_at` | Registration closes by the start. |
| `DatePicker` | Post `expires_on` | The last day the post is shown. |
| `TimePicker`, `without_seconds` | AgendaItem `starts_at` | A slot's time on the meetup's day. |
| `Hidden`, `default` | Subscriber `source`, `default("panel")` | Imports write `import`, the website `website`. |
| `FileUpload::image`, `disk("local")`, `directory`, `accepted_file_types`, `max_size_kb` | Post `cover` | Licensed photos stay private; previews are signed. |
| `visibility(FileVisibility::Public)` | Staff `avatar` | Avatars show on the website. |
| `FileUpload` on a list, `reorderable` | Venue `photos` | The first photo leads. |
| `accepted_file_types(["application/pdf"])` | Meetup `slides` | Speakers' decks after the meetup. |
| `RichEditor` on HTML, `disable_toolbar_buttons([RichEditorTool::H1])`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` | Post `content` | The title is the page's `h1`; images stay on the private disk. |
| `RichEditor` on TipTap JSON, `toolbar_buttons`, `file_attachments_visibility` | Meetup `description` | A short public blurb with a small toolbar. |
| `MarkdownEditor`, `toolbar_buttons` | Comment `body` | Readers write Markdown with code blocks. |
| `MarkdownEditor`, `disable_toolbar_buttons([MarkdownEditorTool::Table])`, `max_length` | Issue `intro` | Email clients mangle tables. |
| `ColorPicker` | Category `color` | A section's accent on the website. |
| `TagsInput::suggestions` | Meetup `topics` | |
| `TagsInput::separated(",")` | Meetup `keywords` | The event page's meta keywords. |
| `KeyValue`, `key_label`, `value_label`, `key_placeholder`, `value_placeholder` | Venue `details` | Wi-Fi network, door code, contact. |
| `ToggleButtons::options`, `colors`, `icons`, `grouped`, `default` | Meetup `kind` | |
| `ToggleButtons::multiple` | Venue `amenities` | Wi-Fi, step-free access, projector, parking, each with its icon. |
| `ToggleButtons::boolean` | Issue `track_opens` | |
| `Repeater`, `item_label`, `add_action_label`, `max_items`, `cloneable`, `collapsible`; nested `required_when` | Meetup `speakers` | Guest speakers have no account; a keynote speaker leaves an email. |
| `Repeater::min_items`, `without_reordering` | `AddSpeakers` modal | At least one speaker, appended in any order. |
| `Repeater::has_many`, `order_column` | Meetup `agenda_items` | Slots are records, written in order, each under `AgendaItemPolicy`. |
| `Builder`, `block`, `collapsed`, `max_items`, `cloneable`; `hidden_label` in a block | Issue `sections` | A newsletter is composed from heading, story and sponsor blocks. |
| `CustomField` (`MapPicker`) | Venue `location` | A venue has a place on the map. |
| `TextEntry` in a form | Post `created_at`, word count `TextEntry::state`, both `hidden_on(Operation::Create)` | |
| `TextEntry::visible_on(Operation::View)` | Staff `email_verified_at` | Only the profile tells when the email was verified. |

### Field behaviour and layouts

| Feature | Place | Why there |
|---|---|---|
| `label`, `placeholder`, `helper_text`, `column_span_full`, `Form::columns` | Throughout; Venue form `columns(2)` | |
| `hint`, `hint_icon`, `disabled` | Post `canonical_url`, "Set on import" | Only the posts import sets it. |
| `visible_when`, `field(..).is_true()` | Post `published_at` | |
| `field(..).is_in(..)` | Post `reviewer_id`, while `stage` is `InReview` or `Ready` | |
| `and`, `filled()` | Meetup `stream_key`, once `online` and `stream_url` is filled | |
| `hidden_when`, `prohibited_if(Meetup::online, true)` | Meetup `venue_id` | An online meetup has no venue. |
| `required_when`, `disabled_when`, `prohibited_unless(Meetup::paid, true)` | Meetup `price` | A price only for paid entry. |
| `unique_where`, `validation_message(RuleKind::Unique, ..)` | Category `name`, unique among top-level categories | News › Releases and Events › Releases may share a name. |
| `derive_from(.., Derive::Slug)` | Category `slug` | |
| `derive_from(.., Derive::Copy)` | Post `seo_title`, from `title` | Search engines get the title until edited. |
| `derive_from(.., Derive::Lowercase)` | Tag `handle`, from `name` | |
| `dehydrate_state` | Subscriber `email`, lowercased | |
| `Section`, `description`, `collapsible` | Post "Publishing" | |
| `Section::collapsed` | Post "Search engines" (`seo_title`, `canonical_url`) | Rarely opened. |
| `Grid`, `Breakpoints` | Post `stage` and `tags`, two columns from `md` | |
| `Tabs`, `Tab::icon`, `vertical` | Staff form: Profile, Security, Beats | A person's settings read down a list. |
| `Wizard`, `Step::description`, `Step::icon` | Issue form: Compose, Sections, Schedule | A campaign is built step by step; each step is validated over Precognition. |
| `Fieldset`, `columns` | Venue "Address" | |
| `Fieldset::without_border` | Meetup "Discovery" (`topics`, `keywords`) | |
| `Group`, `columns`, `visible_when` | Meetup times (two columns); the online group | |
| `Callout`, `status`, `description` | Meetup online group (`Status::Info`, "Online meetups are recorded"); Issue Schedule step (`Status::Warning`, sent on Hanoi time) | |

### Tables

| Feature | Place | Why there |
|---|---|---|
| `TextColumn::sortable`, `searchable`, `toggleable` | Every list | |
| `description(Post::excerpt)` | Post `title` | The teaser under the headline. |
| `badge`, `labels(Stage::options())`, `colors` | Post `stage`; Comment `status`; Subscriber `status` | |
| `relationship`, sortable and searchable | Post author; Meetup venue with `icon(Icon::MapPin)` | |
| `count` | Post comments; Category posts; Tag posts | |
| `exists` | Meetup `agenda_items` ("Agenda") | Organisers spot meetups without a programme. |
| `sum`, `visible_when(PostPolicy::view_fee)`, `header_tooltip` | Staff: fees over `posts` | Only admins see pay. |
| `avg` | Staff: average reading time over `posts` | |
| `money("VND")` | Post `fee`; Meetup `price` | |
| `numeric`, `suffix`, `visible_from(Breakpoint::Md)`, `toggleable_hidden_by_default` | Post `reading_time` | |
| `date_time`, `date`, `since`, `time` | Post `published_at`; Post `expires_on`; Comment `created_at`; Meetup `ends_at` | |
| `list`, `limit_list(2)` | Meetup `languages` | |
| `limit` | Issue `subject` | |
| `line_clamp(2)`, `tooltip` | Comment `body` | Moderators read the start; the tooltip says where the rest is. |
| `copyable`, `prefix("#")` | Tag `handle` | Editors paste hashtags into social posts. |
| `placeholder` | Post category ("Uncategorized"); Meetup `capacity` ("Unlimited") | |
| `default` | Post `fee`, `default(0)` | Staff writers' posts carry no fee and show ₫0. |
| `color` | Meetup `kind` | |
| `width`, `alignment` | Comment `status` (`width("8rem")`); Post `published` (`Alignment::Center`) | |
| `TextColumn::computed`, `sortable_by` | Subscriber name, `sortable_by([Subscriber::last_name, Subscriber::first_name])` | |
| `IconColumn::boolean` | Post `published` | |
| `true_icon`, `false_icon`, `true_color`, `false_color` | Meetup `online` (`Icon::Video`, `Icon::MapPin`) | |
| `IconColumn::icons`, `colors` | Meetup `kind` | |
| `ImageColumn::alt`, `disk`, `size` | Post `cover` | |
| `circular`, `decorative`, `default_url` | Staff `avatar` | The name beside it says who. |
| `stacked`, `limit(3)`, `visibility` | Venue `photos` | |
| `CustomColumn` (`LocationColumn`) | Venue `location` | Coordinates as a link to the map. |
| `TernaryFilter`, `true_label`, `false_label`, `placeholder` | Post `published`; Post `cover` ("With a cover") | |
| `TernaryFilter::default(true)` | Subscriber `confirmed_at` | Support works with confirmed readers. |
| `SelectFilter::multiple`, `placeholder` | Post `stage` | |
| `SelectFilter::relationship`, `preload`, `has_empty_option`, `empty_option_label` | Post category ("Uncategorized") | |
| `SelectFilter::relationship`, `searchable` | Comment post | Searches posts on the server. |
| `SelectFilter::default` | Subscriber `status`, `Subscribed` | |
| `DateFilter` | Comment `created_at`; Subscriber `created_at` | |
| `QueryFilter::toggle`, `default` | Posts `mine`; Meetups `upcoming` (on by default) | |
| `filters_layout(FiltersLayout::AboveContent)` | Posts | |
| `filters_layout(FiltersLayout::Dropdown)` | Subscribers | |
| `tabs`, `Tab::icon`, `filter`, `badge_count` | Comments: Pending, Approved, Spam | The moderation queue. |
| `default_sort` | Comments, newest first; Meetups by `starts_at` | |
| `empty_state_heading`, `empty_state_description`, `empty_state_icon` | Comments | An empty queue. |
| `poll` | Comments, every 30 s | New comments arrive while moderating. |
| `split_search_terms(false)` | Comments | Moderators paste an exact spam phrase. |
| `max_selectable_records(500)` | Comments | Bulk moderation is capped. |
| `without_record_url` | Comments | Moderation happens in the row's actions. |
| `Table::searchable([Post::id, Post::slug])` | Posts | Find a post by its ID or its URL. |
| Number pages (default) | Posts, Comments, and the rest | Tabs count by number. |
| `cursor_paginate` | Subscribers; the Reviews relation manager | No count on a large list. |
| `select_current_page_only` | Subscribers | Cursor pages have no total to select across. |
| `simple_paginate` | Staff → Posts relation manager | The staff list already counts posts. |
| `paginated`, `default_pagination_page_option` | Subscribers, `paginated([25, 50, 100])`, 50 | Audience lists are long. |
| `without_create_another` | Issues | Issues are numbered one at a time. |
| `fn export`, `ExportAction`, streamed CSV with the default row cap (50,000) and timeout | Posts | Editors plan the week in a spreadsheet and send syndication partners the list, as the search and filters narrow it, with no worker. |
| `ExportColumn::new(Post::canonical_url)`, `label` | Posts: "Original URL" | Partners need the original of a syndicated post, which the list doesn't show. |
| Queued export over `queue::batch` above the row cap, with the download notification to its initiator alone | Posts, above 50,000 rows | The whole archive, for a partner's audit, can't stream within a request. |
| `ExportAction::format(ExportFormat::Xlsx)`, always queued | Subscribers | The newsletter's mailing service and the sponsors' reports take a workbook. |
| `fn import`, `ImportAction`, `ImportColumn::new`, `label`, `required_mapping`, `ImportColumn::relationship`, `resolve_record`, the failed rows' CSV | Posts: title, "Original URL", excerpt and Category by name, resolved by `canonical_url` | Partners' feeds are syndicated, and importing a feed again updates its posts rather than filing them twice. |
| `resolve_record` as an upsert, `fill_on_create`, the default `max_rows` (10,000) and `chunk_size` (100) | Subscribers: email, names, editions and language, resolved by email, `source = import` | The meetups' sign-up sheets and partner newsletters' lists; a reader already on the list is updated by their address. |

### Entries (View pages)

| Feature | Place | Why there |
|---|---|---|
| `TextEntry::relationship` with `badge`, `prefix("#")`, `limit_list(5)`, `placeholder` | Post: author, tags by `handle` | |
| `limit` | Post `seo_title`, `limit(60)` | What search engines show. |
| `badge`, `labels`, `colors` | Post `stage`; Subscriber `status` | |
| `url`, `open_url_in_new_tab`, `copyable` | Post `canonical_url` | |
| `line_clamp` | Post `excerpt` | |
| `date_time`, `date`, `since`, `numeric`, `suffix`, `tooltip` | Post Publishing and Activity sections | |
| `Section::lazy`, `collapsible` | Post Activity | Comments load once the section shows. |
| `RepeatableEntry::relationship`, `hidden_label` | Post comments | |
| `RepeatableEntry::grid` | Venue meetups (two columns) with `money` and `time` | |
| `IconEntry::boolean` | Post `published` | |
| `IconEntry::icons`, `colors` | Post `visibility` (`Icon::Globe`, `Icon::Users`, `Icon::Lock`) | |
| `ImageEntry::alt`, `disk`, `placeholder` | Post `cover` | |
| `ImageEntry::stacked`, `limit`, `size` | Venue `photos` | |
| `KeyValueEntry`, `key_label`, `value_label` | Venue `details` | |
| `CustomEntry` (`LocationEntry`) | Venue `location` | A static map. |
| `inline_label`, `alignment`, `icon` | Venue `address`, `capacity`; Subscriber `email` (`Icon::Mail`) | |
| `list`, `bulleted` | Subscriber `interests` | |
| `Infolist::columns` | Venue (two columns) | |

### Actions

| Feature | Place | Why there |
|---|---|---|
| `Action` with an `Input` and a modal `schema`, `requires_confirmation`, `visible`, `Notification::body` | `Publish` on posts | Publish now or at a time. |
| `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`, `rate_limit` | `ChangeAuthor` on posts | Hand a post to another writer; five times a minute. |
| `slide_over`, a `Repeater` input | `AddSpeakers` on meetups | A long list of speakers. |
| `UrlAction`, `open_url_in_new_tab` | `open_original` on posts | Where a syndicated post first ran. |
| `ActionGroup`, `EditAction`, `DeleteAction` | Posts and Meetups rows | |
| `ViewAction` with `in_modal` | Categories | A category shows little. |
| `icon_button`, `color`, `tooltip` | `Approve` (`Color::Success`) and `MarkAsSpam` (`Color::Danger`) on comments | One click per comment. |
| `authorization_tooltip` | `MarkAsSpam` | Viewers see why it is disabled. |
| `button`, `disabled` | `SendTestIssue` on issues, disabled while the issue has no section | |
| `requires_confirmation` without input | `RegenerateApiToken` on staff, admins only | Rotate a departing writer's token. |
| `BulkAction`, `deselect_records_after_completion`, `rate_limit` | `PublishSelected` on posts | |
| `BulkActionGroup`, `DeleteBulkAction` | Comments: `ApproveSelected`, `MarkSelectedAsSpam`, delete; Staff: delete | |
| `BulkAction` with a `Repeater` input | `AddSpeakersToSelected` | A touring speaker visits several meetups. |
| `UnsubscribeSelected` (`BulkAction`, `requires_confirmation`) | Subscribers | |
| `PageAction` without input | `PurgeCache` on Settings | Readers get fresh pages. |
| `PageAction` with an input | `SendTestEmail` on Settings | Check the publication's mail settings. |
| `PageAction` with a `Repeater` input, denied by role | `InviteStaff` on Settings, admins only | Each invitee's account opens with an unknown password, which they set through the panel's password reset. |
| `ActionResult`, `Notification`, `Status` | Every action's toast, and the profile's "Profile saved." | |

### Relation managers

| Feature | Place | Why there |
|---|---|---|
| Has-many manager, default `CreateAction`, `EditAction`, `DeleteAction`, `icon` | Staff → Posts | A writer's work, created as theirs. |
| `foreign_key`, `label`, `AssociateAction`, `DissociateAction` | Staff → Reviews (`reviewed_posts`) | An editor assigns and releases reviews. |
| Belongs-to-many manager, `CreateAction`, `AttachAction`, `EditAction`, `DetachAction` | Post → Tags | |
| `RelationManager::eager` | Venue → Meetups | A venue's page is about its meetups. |
| Read-only managers on the View page | Staff, Venues | |

### Pages, extensions, events and the shell

| Feature | Place | Why there |
|---|---|---|
| `#[halogen::page]`: `components`, `mount`, `submit`, `header_actions`, `policy`, `navigation_group` | `SettingsPage` (the `Setting` row) | A singular resource: the publication's settings. |
| `CustomPage`, typed `Props` exported with ts-rs | `CalendarPage` ("Calendar") | The month's published and scheduled posts, in the Posts resource's scope, and its meetups need a calendar that no schema page renders. |
| `asset_module` with `registerHalogenComponent` and `registerHalogenPage` | `public/build/halogen-extensions.js` | Registers `MapPicker`, `LocationColumn`, `LocationEntry`, the dashboard's `NextMeetup` and `Calendar`. |
| `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan`, `#[listener(at_dispatch)]` | `src/listeners.rs` → `AuditEntry` | The magazine keeps an audit log that commits with each write. |
| `halogen::events::{ACTOR, PANEL}` in a job | `ReindexPost`, dispatched by `after_save` | The site's search index learns who saved. |
| `HasLabel`, `HasOptions`, `#[label]`, `Input`, `Blocks`, `Action`, `halogen::TS` derives | The enums, `Speaker`, `IssueSection`, action inputs, custom props | |

### Plugins (P18)

| Feature | Place | Why there |
|---|---|---|
| `Plugin<User>` with `ID`, `SCHEMA` and `Config`, `Panel::plugin` | `Redirects` in `src/admin/plugins/redirects/`, added last to the panel | A post's slug follows its headline, so a better headline would break every link to the post; the plugin keeps the old ones. |
| A `#[derive(Section)]` config section | `RedirectsConfig`: `REDIRECTS_POST_PATH`, `/posts/` by default | Where the website serves a post is the deploy's to set; the listener, the page and the notice build links from it. |
| A plugin's resource | `RedirectResource` (`Redirect`) in Administration, under `RedirectPolicy`: editors and admins keep the links, viewers read them. The old link's `dehydrate_state` keeps a pasted link as its path, as Check a link reads one | Editors add the links that no rename made, such as the old feed's (`/rss` → `/feed`, 308). |
| A plugin's page with a `PageAction` | Check a link (`CheckLinkPage`), whose `CheckLink` takes a reader's link whole and tells where it leads | Support answers readers whose bookmark no longer works. |
| A plugin's `navigation_item` with `visible` | Search Console in Administration, `visible(RedirectPolicy::create)` | Where the editors find the links that readers no longer reach. |
| `render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, ..)`, `HookComponent` with typed props exported by ts-rs | The end of the sidebar's navigation, for every staff member | A writer reads that a better headline breaks no link. |
| `AssetModule::new(..).components([..])`, the manifest the boot checks | `public/build/redirects.js`, the plugin's own module, which registers `RedirectsNotice` | The plugin ships the renderer of each component it declares, or the panel doesn't boot. |
| `RecordUpdated` and `RecordCreated` from a plugin, `#[listener(at_dispatch)]` | `keep_old_post_links`: a post's new headline keeps its old link, leads earlier links straight to the new one, and frees the new one when it was the post's own. It and `reserve_old_links` refuse a headline whose link is another post's old link or an editor's redirect | The link commits or rolls back with the save, and a writer can't take over the readers of another post's old link. |
| `assert_plugin_conforms`, and the boot report that names the plugin | `tests/panel/plugins.rs` | `cargo test` checks the plugin against the contract before a deploy boots it. |
| Login, logout, throttle, CSRF and 419 toast, `appearance` cookie, history encryption, uploads, field and filter option endpoints, Precognition | The panel's routes | Exercised by the areas above and `tests/panel`. |
| The E2E scenarios in CI | `e2e/`, on P43's seed, in the `e2e` job of `.github/workflows/tests.yml` | Every scenario above runs against Postgres with axe on each pull request. |
| Generators (`halogen:install`, `make:halogen-*`) | `tests/install.rs` on the skeleton fixture; `make:halogen-exporter` and `make:halogen-importer` add to a users resource there, which compiles against the demo's `User` | They write into a fresh app, not the demo. |
| The agent skill that `halogen:install --agents` writes | Its samples, a posts resource, `Publish` and a test of both, compile as doctests of `src/lib.rs` against the newsroom's `Post`, `PostResource` and `StaffResource` | The skill teaches a coding agent the magazine's own resource, action and test, so a sample that drifts from Halogen fails `cargo test`. |

### Widgets (P11), notifications (P13) and auth pages (P14)

| Feature | Place | Why there |
|---|---|---|
| `StatsOverviewWidget`, `.eager()` | Dashboard: subscribers with their 30-day trend, pending comments, upcoming meetups | The editor-in-chief's morning. |
| `Stat::sum(Post::fee)`, `Stat::money`, `.can_view(..)` | Dashboard, "Writer fees this month": the fees and the highest fee in VND, admins only | Pay is private; a month before any fee shows ₫0. |
| `ChartWidget` line, `Trend::count(..).per(Interval::Day).last(30)`, `.cache(..)` | Dashboard: new subscribers per day | The count is expensive and changes slowly. |
| Doughnut chart | Dashboard: published posts by section | |
| `TableWidget` (`pending-comments[page]`), `filter`, `default_sort`, `.poll(..)` | Dashboard: pending comments, newest first, in the moderation queue's table | New comments arrive while the moderators work. |
| Dashboard filters (typed `Input`), `after_or_equal` | Dashboard: From and To, which the new subscribers' chart counts | A Category filter waits on relationship selects in dashboard filters (roadmap Backlog). |
| `CustomWidget` | Dashboard: the next meetup, with its venue's map | Reuses the map component. |
| `header_widgets` with a bar chart | Posts index: posts published per week | |
| `header_widgets` with area and pie charts | Subscribers index: audience growth; subscribers by status | |
| `footer_widgets`, record-aware | Venue View: meetups held and seats reserved | |
| Database notification, notification action URL, `mark_as_read` | Reviewer chosen on a post, `ChangeAuthor`'s new author, and `Publish` of another writer's post, which tells its author: "Open the post" | An editor publishes a contributor's posts. |
| `persistent` notification with an action | `Publish`'s toast, with "View post" | The editor opens what they published, or closes the toast. |
| Bell, list, mark read, unread count | The shell, for every staff member | |
| `Panel::password_reset()` | Staff log in | `InviteStaff`'s invitation links to the forgot-password page; a reset link of its own waits on `Passwords` outside a request (roadmap Backlog, U20). |
| `Panel::email_verification()` | Staff log in | The seeded invitee is unverified. |
| `Panel::profile::<ProfilePage>()` with an extended form and a password change | Staff: `bio`, `locale` | A new email needs the current password. The `avatar` waits on file uploads on schema pages (roadmap Backlog). |

### Planned phases

Each later phase lands its feature here; its spec's acceptance names the same place.

| Phase | Place in the domain |
|---|---|
| P12 global search | Posts (title, excerpt), Staff (name, email), Subscribers (email, name), Meetups and Venues; contributors' results never link to a post's View page. |
| P15 MFA | Required for admins and editors; each staff member sets it up on their profile, with recovery codes; the Staff form's Security tab shows whether a colleague has it, with an admin's reset. |
| P16 panels and tenancy | The contributors' portal at `/write` (`path`, `locale("vi")`, `without_login`); a `Publication` tenant (The Forge and its sister title, The Anvil) owns posts, taxonomy, issues and subscribers, and comments through their post; staff and events are shared. |
| P19 docs | Examples come from the demo, and the coverage map links each feature to its docs page. |
| P20 eject | The asset module's components are the registry's test bed. |
| P26 inline editing | `SelectColumn` on Comment `status`, `ToggleColumn` on Post `featured`, `CheckboxColumn` on Post `comments_enabled`, `TextInputColumn` on Post `reading_time`; `reorderable(Category::position)`, on a column P26 adds, orders the website's menu; a fee summary on the posts table for admins. |
| P37 soft deletes | Comments: moderators delete, editors restore, admins force-delete. |
| P38 realtime | A broadcast toast when an editor publishes a contributor's post; the Comments list goes live; presence and the "someone else saved" banner on the post form; the benchmark on subscribers at 10k and 1M rows. |
| P39 durable work | Issue `Send` as a queued action over the subscribers; `UnsubscribeSelected` queued; the subscribers import as a workflow. |
| P40 search and counts | Full-text search on posts; `Count::Capped` on subscribers. |
| P41 operability | `halogen:doctor` on the demo's schema; snapshots per role (`posts.admin.json`, `posts.contributor.json`); smoke tests per resource. |
| P42 SPA UX | Drafts on the post form, never the staff password; key bindings on `Publish` and `Approve`; the column manager on posts. |

### Test helpers

The feature tests use every `halogen::testing` helper in the area that owns its feature:

| Helpers | Area |
|---|---|
| `index`, `create`, `store`, `edit`, `update`, `show`, `*_url`, `prop`, `query`, `FormData::{set, set_relationship, version}` | `tests/posts`, `tests/staff`, and each area's CRUD |
| `submit`, `reload` | `tests/pages`, `tests/panel`; `tests/staff` |
| `FormData::set_virtual`, `store_raw`, `update_raw` | `tests/staff` (password confirmation), `tests/panel` (hostile payloads) |
| `search`, `sort`, `filter`, `options` | `tests/posts`, `tests/staff`, `tests/audience` |
| `filter_options` | `tests/comments` |
| `call_action`, `call_bulk_action`, `call_bulk_action_on_matching`, `assert_record_action_visible`, `assert_record_action_hidden`, `assert_notified` | `tests/posts`, `tests/comments`, `tests/events` |
| `page`, `call_page_action` | `tests/pages` |
| `link`, `linkable` | `tests/posts`, `tests/staff` |
| `relation_manager` | `tests/staff`, `tests/posts`, `tests/events` |
| `assert_plugin_conforms` | `tests/panel` (the Redirects plugin) |
| `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`, `assert_table_column_exists`, `assert_table_filter_exists` | `tests/posts`, `tests/audience` |
| `assert_form_field_*`, `assert_has_form_errors`, `assert_has_no_form_errors` | `tests/posts`, `tests/staff` |
| `form_field` | Each area's form tests |
| `assert_record_allowed`, `assert_record_forbidden` | `tests/posts` (roles) |
| `assert_write_event` | `tests/posts` (writes and actions) |
| `assert_database_notification_sent` (P13) | `tests/posts` (reviewer chosen) |
| `export`, `import`, `assert_export_queued`, `assert_import_queued` | `tests/posts`, `tests/audience` |

### Not placed

These have no honest place in the domain. Each is decided:

- **Sibling rules whose placed sibling shares their code path:** `gt`, `gte` and `lt` (beside `lte`), `before` (beside `after`, `after_or_equal` and `before_or_equal`), `max_date` (beside `min_date`), `ImageEntry::circular` (beside `ImageColumn::circular`), `TextEntry::color` (beside `colors`), `format_state` (beside `dehydrate_state`). Crate unit tests cover their rules and schema; README documents them.
- **Rules no field of a magazine needs:** `declined`, `same`, `prohibited`, `prohibits`, `hex_color` (the `ColorPicker` validates its own value) and `uuid`. Crate unit tests and README.
- **Layout and limit knobs:** `column_span` and `column_start` (the forms span whole rows or follow their grid), a text column's `wrap` (`line_clamp` wraps), a column's unconditional `hidden()`, `Table::record_url`, `Repeater` and `Builder` `without_adding` and `without_deleting`, `max_items_for_processing` and `without_max_items_for_processing` (the default 500 cap is tested on the meetup's speakers), `TableWidget::per_page` (the moderation queue keeps the comments table's own size), `ExportAction::max_rows` and `timeout`, `ImportAction::max_rows` and `chunk_size` (the posts and subscribers keep the defaults, which their tests reach), and `ExportAction::queued` (the posts stream below the row cap and the subscribers' workbook is always queued, over the same batch). README and crate tests.
- **The other render hooks and a plugin's custom page:** `HeadEnd`, `BodyEnd`, `LoginFormBefore`, `LoginFormAfter`, `SidebarNavStart`, `ContentBefore`, `ContentAfter`, `UserMenuBefore` and `UserMenuAfter` share `SidebarNavEnd`'s code path, and `AssetModule::pages` that of `components`. The magazine needs no second notice, and the Calendar is the host's own page. Crate unit tests (`plugin.rs`, `render_hook.rs`) and Vitest (`render-hook.test.tsx`) cover them.
- **The boot checks that a plugin can't fail on the domain:** a schema version mismatch, a component that no module of the plugin lists and an unset config section. The Redirects plugin is built with the demo and lists its component, so each check's fixture is a misused plugin of the crate's unit tests (`crates/halogen/src/plugin.rs`). The Redirects plugin added twice and a slug that it takes fail in `tests/panel/plugins.rs`, and so do a dashboard's and a resource's custom widget that no module of the plugin lists, whose fixtures are a plugin and a resource of that test.
- **Security opt-outs:** `without_projection`, `without_version_check`, `without_history_encryption`, `any_user`, `ExportColumn::without_formula_injection_protection`. The reference app keeps the secure defaults. Their tests stay where they are, and a test-local fixture is allowed for them.
- **Sources added to the Content Security Policy:** `Panel::content_security_policy` and `ContentSecurityPolicy::add`. The Forge serves its logos, avatars, map and scripts from its own origin, so its policy needs no other source. Crate tests in `csp.rs`.
- **The version hash fallback:** every demo model has `updated_at`, as a real app's do; P22's unit test covers it.
- **The macro's `user` argument and the relation manager's `model_label`, `plural_model_label`, `version` and `database_transactions`:** the demo has one user model and its managers inherit their resources' settings. Crate tests and README.

Three features have their place but aren't built there yet, and the roadmap's Backlog holds each: a save's toast from a write hook (the subscribers' `after_create`, "Confirmation email sent"), a relationship select among the dashboard's filters (Category), and a reset link that a page action sends (`InviteStaff`).
