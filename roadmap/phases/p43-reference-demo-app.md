# P43: Reference demo app

- **Status:** done
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T43.9–T43.10, and the earlier tasks stay done.
- **Effort:** about 14 d (+3 d for the v1 audit additions)
- **Source:** the maintainer's request for a reference example that is designed, not patched together (2026-12-03); D23, D36; `AGENTS.md` (Conventions, Demo)

- **Milestone:** M4; T43.9 in M5, T43.10 in M7
- **Depends on:** M3; M4 row 1: P11, P13, P14
- **Priority:** must-v1. P36 runs the demo's E2E in CI, P19 draws its docs from it, and every later phase lands its feature in it.
- **Goal:** `rust/examples/demo` becomes one coherent application, The Forge, in which every Halogen builder, option, page, widget and test helper sits where the domain needs it. Today the demo grew phase by phase: `Announcement` exists to show field conditions, `Post::sponsored` is always false to show `declined()`, `Post::starts_on` means nothing, the meetup has two agendas (a builder and a has-many repeater), personas are email suffixes such as `@ghostwriter.test`, and `KeyValueEntry`, `simple_paginate()` and about twenty options have no home. P43 replaces that with a designed domain, squashed migrations, a deterministic seed that serves the E2E scenarios, tests grouped by domain area, and a coverage map that every later feature updates.

## Domain

**The Forge, an independent software magazine and its community.** Editors commission, review and publish articles; moderators run the comments, the meetups and the newsletter's audience; admins pay the writers.

A newsroom needs rich and Markdown text, licensed media, a taxonomy, an editorial workflow with roles, moderation queues, events with venues, agendas and speakers, a large subscriber list with imports and exports, a newsletter composed from blocks, dashboards and notifications, so every feature answers a job someone at the magazine does. It keeps today's posts, categories, tags, comments, meetups, agenda items and users, so most data, tests and E2E scenarios migrate by renaming rather than rewriting.

### Roles

Personas are a `role` column on `User`, an enum (`#[derive(Enum, HasLabel, HasOptions)]`), never an email suffix. Factories get one state per role (`User::factory().author()`); the default factory user is an `Editor`.

| Role | Who | Abilities that differ from an editor's |
|---|---|---|
| `Admin` | Editor-in-chief, publisher | Everything. Only admins see and set writers' fees, edit another admin, invite staff, delete staff and regenerate a staff member's API token. |
| `Editor` | Section editors | Every post, the taxonomy, issues and settings. Publish, feature, choose reviewers. |
| `Author` | Staff writers | The `query` scope keeps them to their own posts and their own staff record. They can't change a published post (`before_save`), feature one or choose its reviewer, curate tags, or see subscribers. |
| `Contributor` | Freelance writers | As an author, and also: no View page of any post (its licensed cover stays private), no list of categories or tags, and an editor publishes their posts. |
| `Moderator` | Community managers | Comments, meetups, venues and subscribers. They write no posts and have no staff list, so a post's author filter offers them no one. They edit a meetup's logistics but not its agenda, which is the editors' programme. |
| `Viewer` | Board members, analysts | Read everything but subscribers; write nothing. |

Record rules stay on the record, not the role: nobody deletes themselves, a published post must be unpublished before it is deleted, and a confirmed agenda slot can't be removed, only rescheduled.

### Models

Every model has `id`, `created_at` and `updated_at`, and `halogen::columns!`. Enums derive `Enum`, `HasLabel` and `HasOptions` and are stored by their serde name.

| Model | Key columns | Relations |
|---|---|---|
| `User` (staff) | `name`, `email` (unique), `email_verified_at`, `password: PasswordHash`, `remember_token`, `role: Role`, `bio`, `avatar` (path on `public`), `locale` (`en` or `vi`), `api_token` (serialized for the host's own API, never shown by the panel) | `posts` (has many), `reviewed_posts` (has many, `reviewer_id`), `categories` (belongs to many, the editor's beats, pivot `category_user`) |
| `Post` | `user_id` (author), `reviewer_id?`, `category_id?`, `subcategory_id?`, `title`, `slug` (model hooks), `seo_title?`, `excerpt?`, `content?` (HTML), `cover?` (path on `local`), `cover_licensed: bool`, `stage: Stage` (`Pitch`, `Draft`, `InReview` labelled "In review", `Ready`), `published: bool`, `published_at?`, `expires_on?: civil::Date`, `visibility: Visibility` (`Public`, `Members`, `Private`), `comments_enabled: bool`, `featured: bool`, `reading_time?: i32`, `fee?: i64` (VND), `canonical_url?` (set by the posts import), `lock_version: i64` | `user`, `reviewer`, `category`, `subcategory` (belongs to), `comments` (has many), `tags` (belongs to many, pivot `post_tag`) |
| `Category` | `parent_id?`, `name`, `slug` (route key), `color?` (hex) | `parent` (belongs to), `posts` (has many) |
| `Tag` | `name` (unique), `handle` (unique lowercase hashtag) | `posts` (belongs to many) |
| `Comment` | `post_id`, `author_name`, `author_email`, `body` (Markdown), `status: CommentStatus` (`Pending`, `Approved`, `Spam`), `ip_address?` | `post` (belongs to) |
| `Venue` | `name`, `address`, `city`, `country_code` (ISO 3166 alpha-2), `postal_code?`, `phone?`, `website?`, `capacity: i32`, `amenities: Json<Vec<Amenity>>`, `details: Json<BTreeMap<String, String>>`, `photos: Json<Vec<String>>` (paths on `public`), `location?: Json<Value>` (`{ lat, lng }`) | `meetups` (has many) |
| `Meetup` | `venue_id?`, `title`, `kind: MeetupKind` (`Talk`, `Workshop`, `Social`), `level: Level` (`Open`, `Beginner`, `Intermediate`, `Advanced`, `Masterclass`), `starts_at`, `ends_at?`, `registration_closes_at?`, `online: bool`, `stream_url?`, `stream_key?` (`#[serde(skip)]`), `capacity?: i32`, `reserved_seats: i32`, `paid: bool`, `price?: i64` (VND), `topics: Json<Vec<String>>`, `keywords?` (comma-separated), `languages: Json<Vec<String>>`, `audiences: Json<Vec<Audience>>`, `description?: Json<Value>` (TipTap), `slides: Json<Vec<String>>` (PDFs on `public`), `speakers: Json<Vec<Speaker>>` | `venue` (belongs to), `agenda_items` (has many) |
| `AgendaItem` | `meetup_id`, `title`, `starts_at: civil::Time`, `minutes?: i32`, `position: i32`, `confirmed: bool` | `meetup` (belongs to) |
| `Subscriber` | `email` (unique), `first_name`, `last_name?`, `status: SubscriberStatus` (`Pending`, `Subscribed`, `Unsubscribed`, `Bounced`), `interests: Json<Vec<String>>` (the newsletter's editions), `locale`, `source` (`panel`, `import` or `website`), `confirmed_at?` | none |
| `Issue` (newsletter) | `number: i32` (unique), `subject`, `preheader?`, `intro?` (Markdown), `sections: Json<Vec<IssueSection>>` (blocks), `track_opens: bool`, `status: IssueStatus` (`Draft`, `Scheduled`, `Sent`), `send_at?`, `sent_at?` | none |
| `Setting` | one row: `site_name`, `tagline?`, `contact_email`, `comments_enabled_by_default: bool`, `structured_data?` (JSON-LD) | none |
| `AuditEntry` | `event`, `panel`, `resource`, `record_key`, `actor?`, `changes: Json<Vec<FieldChange>>` | none; written by the write-event listeners and `ReindexPost` |

`Speaker` (`name`, `topic`, `minutes`, `email?`, `keynote`, `github?`) and the `IssueSection` blocks (`Heading { content }`, `Story { title, summary, url }`, `Sponsor { name, url, blurb }`) derive `halogen::Input`; `IssueSection` derives `halogen::Blocks`.

### Panel layout

One panel, "The Forge", at `/admin`. Dashboard first, then:

- **Newsroom:** Posts (sort 1), Comments (2, pending badge), Categories (3), Calendar (custom page). Tags have no item: they are managed from a post.
- **Events:** Meetups, Venues. Agenda items have no item: the meetup form writes them.
- **Audience** (collapsible): Subscribers, Issues.
- **Administration** (collapsible): Staff, Settings (schema page), Analytics (external link).

## Coverage map

Every row names one place and why it belongs there. T43.8 copies this map into `rust/examples/demo/README.md`, which is the living copy from then on; this table stays as P43's record. "Not placed" rows are decided at the end of the map.

### Panel (`src/admin/mod.rs`)

| Feature | Place | Why there |
|---|---|---|
| `Panel::new(AdminPolicy::view_panel)` | The panel | Staff with a verified email enter (P14's `email_verification().required()` takes this over). |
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
| `translations("vi", ..)`, `locale_with` | The panel | A Hanoi newsroom: the user's `locale`, else the browser's `Accept-Language`. |
| `resource`, `page`, `custom_page`, `asset_module` | The panel | Every resource and page below; the asset module `/build/halogen-extensions.js`. |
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
| `database_transactions = false` | Subscribers | `after_create` sends the double opt-in mail, which must not wait on a transaction. |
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
| `Select::relationship`, `hidden_on(Operation::Edit)` | Post `user_id` ("Author") | The author is set once. |
| `modify_query`, `searchable_columns`, `option_label`, `editable_for` | Post `reviewer_id` | Verified staff only, found by name or email, shown with their email; editors choose. |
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
| `Toggle`, `on_icon`, `off_icon`, `on_color` | Post `published` | |
| `Toggle::inline`, `default` | Meetup `online`, `inline(false)`, `default(false)` | Its conditions read the default on the create page. |
| `Checkbox`, `visible_for` | Post `featured`, `visible_for(PostPolicy::feature)` | Editors feature. |
| `Checkbox::accepted` | Post `cover_licensed`, `visible_when(field(Post::cover).filled())` | Nobody uploads a cover without the rights to it. |
| `DateTimePicker`, `min_date` | Post `published_at`, `min_date(FOUNDED_ON)` | Back-dated imports can't predate the magazine. |
| `timezone`, `without_seconds`, `prefix_icon` | Meetup `starts_at`, `timezone("Asia/Ho_Chi_Minh")` | Meetups run on Hanoi time, whatever the organiser's own zone. |
| `after` | Meetup `ends_at`, `after(Meetup::starts_at)` | |
| `before_or_equal` | Meetup `registration_closes_at` | Registration closes by the start. |
| `DatePicker` | Post `expires_on` | The last day the post is shown. |
| `TimePicker`, `without_seconds` | AgendaItem `starts_at` | A slot's time on the meetup's day. |
| `Hidden`, `default` | Subscriber `source`, `default("panel")` | Imports write `import`, the website `website`. |
| `FileUpload::image`, `disk("local")`, `directory`, `accepted_file_types`, `max_size_kb` | Post `cover` | Licensed photos stay private; previews are signed. |
| `visibility(FileVisibility::Public)` | Staff `avatar` | Avatars show on the website. |
| `FileUpload` on a list, `reorderable` | Venue `photos` | The first photo leads. |
| `accepted_file_types(["application/pdf"])` | Meetup `slides` | Speakers' decks after the meetup. |
| `RichEditor` on HTML, `without_toolbar_buttons([RichEditorTool::H1])`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` | Post `content` | The title is the page's `h1`; images stay on the private disk. |
| `RichEditor` on TipTap JSON, `toolbar_buttons`, `file_attachments_visibility` | Meetup `description` | A short public blurb with a small toolbar. |
| `MarkdownEditor`, `toolbar_buttons` | Comment `body` | Readers write Markdown with code blocks. |
| `MarkdownEditor`, `without_toolbar_buttons([MarkdownEditorTool::Table])`, `max_length` | Issue `intro` | Email clients mangle tables. |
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
| `label`, `placeholder`, `helper_text`, `column_span`, `column_span_full`, `Form::columns` | Throughout; Venue form `columns(2)` | |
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
| `wrap`, `line_clamp(2)`, `tooltip` | Comment `body` | |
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
| `PageAction` with a `Repeater` input, denied by role | `InviteStaff` on Settings, admins only | P14 then mails each invitee a password link. |
| `ActionResult`, `Notification`, `Status`, `Notification::send` | Every action's toast; Subscriber `after_create` flashes "Confirmation email sent" | |

### Relation managers

| Feature | Place | Why there |
|---|---|---|
| Has-many manager, default `CreateAction`, `EditAction`, `DeleteAction`, `icon` | Staff → Posts | A writer's work, created as theirs. |
| `foreign_key`, `label`, `AssociateAction`, `DissociateAction` | Staff → Reviews (`reviewed_posts`) | Assign and release reviews. |
| Belongs-to-many manager, `CreateAction`, `AttachAction`, `EditAction`, `DetachAction` | Post → Tags | |
| `RelationManager::eager` | Venue → Meetups | A venue's page is about its meetups. |
| Read-only managers on the View page | Staff, Venues | |

### Pages, extensions, events and the shell

| Feature | Place | Why there |
|---|---|---|
| `#[halogen::page]`: `components`, `mount`, `submit`, `header_actions`, `policy`, `navigation_group` | `SettingsPage` (the `Setting` row) | A singular resource: the publication's settings. |
| `CustomPage`, typed `Props` exported with ts-rs | `CalendarPage` ("Calendar") | The month's scheduled posts and meetups need a calendar that no schema page renders. Replaces `ReportsPage`, which P11's widgets supersede. |
| `asset_module` with `registerHalogenComponent` and `registerHalogenPage` | `public/build/halogen-extensions.js` | Registers `MapPicker`, `LocationColumn`, `LocationEntry` and `Calendar`. |
| `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan`, `#[listener(at_dispatch)]` | `src/listeners.rs` → `AuditEntry` | The magazine keeps an audit log that commits with each write. |
| `halogen::events::{ACTOR, PANEL}` in a job | `ReindexPost`, dispatched by `after_save` | The site's search index learns who saved. |
| `HasLabel`, `HasOptions`, `#[label]`, `Input`, `Blocks`, `Action`, `halogen::TS` derives | The enums, `Speaker`, `IssueSection`, action inputs, custom props | |
| Login, logout, throttle, CSRF and 419 toast, `appearance` cookie, history encryption, uploads, field and filter option endpoints, Precognition | The panel's routes | Exercised by the areas above and `tests/panel`. |
| Generators (`halogen:install`, `make:halogen-*`) | `tests/install.rs` on the skeleton fixture | They write into a fresh app, not the demo. |

### Widgets (P11), notifications (P13) and auth pages (P14)

| Feature | Place | Why there |
|---|---|---|
| `StatsOverviewWidget`, `.eager()` | Dashboard: subscribers with their 30-day trend, pending comments, upcoming meetups | The editor-in-chief's morning. |
| `Stat::sum(Post::fee)`, `.visible_for(..)` | Dashboard, "Writer fees this month", admins only | Pay is private. |
| `ChartWidget` line, `Trend::count(..).per(Interval::Day).last(30)`, `.cache(..)` | Dashboard: new subscribers per day | The count is expensive and changes slowly. |
| Doughnut chart | Dashboard: published posts by category | |
| `TableWidget` (`comments[page]`), `.poll(..)` | Dashboard: pending comments | |
| Dashboard filters (typed `Input`) | Dashboard: date range and category | |
| `CustomWidget` | Dashboard: the next meetup, with its venue's map | Reuses the map component. |
| `header_widgets` with a bar chart | Posts index: posts published per week | |
| `header_widgets` with area and pie charts | Subscribers index: audience growth; subscribers by status | |
| `footer_widgets`, record-aware | Venue View: meetups held and seats reserved | |
| Database notification, notification action URL | Reviewer chosen on a post, and `ChangeAuthor`'s new author: "Open the post" | |
| Broadcast toast | `Publish` of a contributor's post tells its author | |
| `persistent` notification | P17's import with failed rows | |
| Bell, list, mark read, unread count | The shell, for every staff member | |
| `Panel::password_reset()` | Staff log in | `InviteStaff` sends the reset link as the invitation. |
| `Panel::email_verification().required()` | Staff log in | Replaces `view_panel`'s verified check; the seeded invitee is unverified. |
| `Panel::profile()` with an extended form and a password change | Staff: `bio`, `locale` | The `avatar` waits on file uploads on schema pages (P30 T30.4). |

### Planned phases

Each later phase lands its feature here; its spec's acceptance names the same place.

| Phase | Place in the domain |
|---|---|
| P12 global search | Posts (title, excerpt), Staff (name, email), Subscribers (email, name), Meetups and Venues; contributors' results never link to a post's View page. |
| P15 MFA | Required for admins and editors; each staff member sets it up on their profile, with recovery codes; the Staff form's Security tab shows whether a colleague has it, with an admin's reset. |
| P16 panels and tenancy | The contributors' portal at `/write` (`path`, `locale("vi")`, `without_login`); a `Publication` tenant (The Forge and its sister title, The Anvil) owns posts, taxonomy, issues and subscribers, and comments through their post; staff and events are shared. |
| P17 import and export | Posts: streamed CSV export, and a CSV import of syndicated posts that sets `canonical_url`. Subscribers: CSV import (upsert by email, `source = import`) and queued XLSX export. |
| P18 plugins | A Redirects plugin: a `Redirect` resource for the old URLs of posts whose slug changed, a page, an Administration item and a render hook. |
| P19 docs | Examples come from the demo, and the coverage map links each feature to its docs page. |
| P26 inline editing | `SelectColumn` on Comment `status`, `ToggleColumn` on Post `featured`, `CheckboxColumn` on Post `comments_enabled`, `TextInputColumn` on Post `reading_time`; `reorderable(Category::position)`, on a column P26 adds, orders the website's menu; a fee summary on the posts table for admins. |
| P36 hardening | The demo panel passes `assert_panel_boots()`, runs under the strict CSP, and its E2E runs in CI. |
| P37 soft deletes and undo | Comments: moderators delete, editors restore, admins force-delete; a bulk Approve undone from its toast. |
| P38 realtime | The Comments list goes live; presence and the "someone else saved" banner on the post form; the benchmark on subscribers at 10k and 1M rows. |
| P39 durable work | Issue `Send` as a queued action over the subscribers; `UnsubscribeSelected` queued; the subscribers import as a workflow. |
| P40 search and counts | Full-text search on posts, on SQLite too; `count_limit(10_000)` on subscribers. |
| P41 operability | `halogen:doctor` on the demo's schema; snapshots per role (`posts.admin.json`, `posts.contributor.json`); smoke tests per resource. |
| P42 SPA UX | Drafts on the post form, never the staff password; key bindings on `Publish` and `Approve`; the column manager on posts. |
| P49 saved views | Comments: a moderator's private "My spam sweep"; Posts: "This week's tutorials", which an editor shares with the newsroom. |
| P53 activity log | The Post View's Activity: the writer's edits, the reviewer chosen, the editor's Publish; the panel's Activity page for admins, filtered from a staff member's View; replaces `AuditEntry` in `src/listeners.rs`. |
| P54 AI access | An editor's read-only "Claude Code" token on her profile, narrowed to Posts and Comments for 30 days; an admin's OAuth consent for Claude with Read and Write on Posts, then the Actions step-up for Publish; an admin revokes a contributor's token from his Staff View; viewers create read tokens only. |
| P55 MCP server | Posts: an editor triages the review desk through Claude (posts in review over a week with no reviewer, assigning herself, publishing the ready ones after confirming), with writers' fees kept out (`without_fields`); Comments: a moderator approves the pending queue and deletes spam after confirming; Issues: the queued Send followed as a task; Subscribers: `McpAccess::none()`, readers' personal data stays out of AI clients. |
| P56 the assistant and its screens | A script over the newsroom's data, with no provider key: an editor finds and publishes the ready posts, a moderator approves a post's comments, the editor-in-chief saves "Publishing this quarter", shares it with the newsroom and pins it, and an editor takes suggestions into a draft. `AI_PROVIDER` puts a real provider in the script's place. |
| P57 dev-time MCP | The Forge's developers ask the `halogen` dev server to describe `PostResource` and run the doctor on the demo's schema before changing a resource. |

### Test helpers

The feature tests use every `halogen::testing` helper in the area that owns its feature:

| Helpers | Area |
|---|---|
| `index`, `create`, `store`, `edit`, `update`, `show`, `*_url`, `submit`, `reload`, `prop`, `path`, `query`, `FormData::{set, set_relationship, version}` | `tests/posts`, `tests/staff` |
| `FormData::set_virtual`, `store_raw`, `update_raw` | `tests/staff` (password confirmation), `tests/panel` (hostile payloads) |
| `search`, `sort`, `filter`, `filter_options`, `options` | `tests/posts`, `tests/comments` |
| `call_action`, `call_bulk_action`, `call_bulk_action_on_matching`, `assert_record_action_visible`, `assert_record_action_hidden`, `assert_notified` | `tests/posts`, `tests/comments`, `tests/events` |
| `page`, `call_page_action`, `link`, `linkable` | `tests/pages` |
| `relation_manager` | `tests/staff`, `tests/posts`, `tests/events` |
| `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`, `assert_table_column_exists`, `assert_table_filter_exists` | `tests/posts`, `tests/audience` |
| `assert_form_field_*`, `assert_has_form_errors`, `assert_has_no_form_errors`, `form_field` | Each area's form tests |
| `assert_record_allowed`, `assert_record_forbidden` | `tests/posts` (roles) |
| `assert_write_event` | `tests/posts` (writes and actions) |
| `assert_database_notification_sent` (P13) | `tests/posts` (reviewer chosen) |

### Not placed

These have no honest place in the domain. Each is decided:

- **Sibling rules whose placed sibling shares their code path:** `gt`, `gte` and `lt` (beside `lte`), `after_or_equal` and `before` (beside `after` and `before_or_equal`), `max_date` (beside `min_date`), `ImageEntry::circular` (beside `ImageColumn::circular`), `TextEntry::color` (beside `colors`), `format_state` (beside `dehydrate_state`). Crate unit tests cover their rules and schema; README documents them.
- **Rules no field of a magazine needs:** `declined`, `same`, `prohibited`, `prohibits`, `hex_color` (the `ColorPicker` validates its own value) and `uuid`. Crate unit tests and README.
- **Layout and limit knobs:** `column_start`, a column's unconditional `hidden()`, `Table::record_url`, `Repeater` and `Builder` `without_adding` and `without_deleting`, `max_items_for_processing` and `without_max_items_for_processing` (the default 500 cap is tested on the meetup's speakers). README and crate tests.
- **Security opt-outs:** `without_projection`, `without_version_check`, `without_history_encryption`, `any_user`. The reference app keeps the secure defaults. Their tests stay where they are, and a test-local fixture is allowed for them (below).
- **The version hash fallback:** every demo model has `updated_at`, as a real app's do; P22's unit test covers it.
- **The macro's `user` argument and the relation manager's `model_label`, `plural_model_label`, `version` and `database_transactions`:** the demo has one user model and its managers inherit their resources' settings. Crate tests and README.
- **Tenant billing hooks:** `Panel::tenant_billing_provider`, `requires_tenant_subscription` and the resource argument of the same name (P16 T16.8, D44). The Forge and The Anvil belong to one publisher, which doesn't bill itself. Crate tests with a provider fixture, and the docs.

## Migration of what exists

### Models, resources and code

| Today | P43 |
|---|---|
| `User` with `recovery_code`, persona emails | Kept. `role`, `bio`, `avatar`, `locale` added; `recovery_code` removed (its tests move to Meetup `stream_key`; P15 brings real recovery codes). `UserResource` becomes Staff. |
| `Post` | Kept. `body` becomes `excerpt` plus `content`; `status` becomes `stage: Stage`; `cost` becomes `fee`; `lock_version`, `seo_title`, `cover_licensed` added; `starts_on`, `sponsored` and `source` removed. |
| `Category`, `Tag`, `Comment`, `AgendaItem` | Kept and extended as in the model table. `Tag`'s `CheckboxList::belongs_to_many` moves to Staff beats. The comment wizard moves to issues. |
| `Meetup` | Kept. `color` moves to `Category`, `location` and `details` to `Venue`, the `agenda` builder to `Issue::sections`, `notes` (Markdown) to `Comment::body` and `Issue::intro`; `starts_at` becomes a `Timestamp`. |
| `Announcement` | Removed. Its features move: `unique_where` and `validation_message` to Category, the explicit `version` to Posts, `database_transactions = false` to Subscribers, conditions on defaults to the Meetup `online`/`price` pair, tabs with badges and `default_sort` to Comments. |
| `AuditEntry`, `listeners.rs` | Kept; the listeners also store `ActionRan` and `BulkActionRan`. `NotePostSaved` becomes `ReindexPost`. |
| `ProfilePage` | Replaced by `SettingsPage`: P14's `Panel::profile()` owns the user's own profile. `RegenerateApiToken` becomes a Staff record action; `ProposeMeetup` is removed (`InviteStaff` covers a page action with a repeater). |
| `ReportsPage` | Replaced by `CalendarPage`. |
| `MapPicker` | Kept, on `Venue::location`; `LocationColumn` and `LocationEntry` added. |
| `Venue`, `Subscriber`, `Issue`, `Setting` | New. |
| Policies on email suffixes | Policies on `Role`. `rg '@[a-z-]+\.test' rust/examples/demo/src` finds nothing. |

The demo keeps the generators' layout (`src/admin/{resources,relation_managers,actions,pages,components}`), so it reads as what `make:halogen-*` grows into.

### Migrations and seed

- **Migrations are squashed** (D36): one `create_<table>_table` migration per table in dependency order (skeleton `users`, `cache`, `jobs`; then `categories`, `category_user`, `tags`, `posts`, `post_tag`, `comments`, `venues`, `meetups`, `agenda_items`, `subscribers`, `issues`, `settings`, `audit_entries`). No `add_*` migration remains.
- **The seed is deterministic:** `database/seeders/{mod,staff,newsroom,events,audience}.rs` write fixed rows from tables in the code, with no Faker, and dates at fixed offsets from the run's date, so every run gives the same records, keys and order. Factories keep Faker for tests.
- **What it seeds:**
  - **Staff:** `test@example.com` (Linh Tran, Admin), and `editor@`, `author@`, `contributor@`, `moderator@` and `viewer@example.com`, one per role, all with the password `password`; `invited@example.com` is unverified.
  - **Newsroom:** seven categories in a tree with colors; twelve tags; 60 posts across authors, stages and categories (30 published, including covers from `database/seeders/media/`); 150 comments (40 pending, 100 approved, 10 spam).
  - **Events:** four venues (Hanoi, Ho Chi Minh City, Da Nang, Singapore) with locations, details and photos; eight meetups (five past, three upcoming; one online, one paid) with agendas of three to five slots, some confirmed, and speakers.
  - **Audience:** 500 subscribers across statuses, interests and locales; six issues (four sent, one scheduled, one draft); the settings row.
  - **Media:** the seed's images and one PDF stay under 300 KB in total and are copied to their disks by the seeder.
- **E2E needs no SQL:** `e2e/seed.sql` and `e2e/list-states.sql` are removed; their rows (a second writer's drafts, more than a page of posts, a moderation queue with tab counts) come from the seed.

### Feature tests

Tests are grouped by domain area, one integration test crate per area with a module per topic (`tests/posts/main.rs` with `mod form; mod table; ..`), which links the app eight times instead of forty-one. Shared helpers (role factories, `FormData` builders) live in `tests/support/mod.rs`, included by each crate.

| Area crate | Ported from |
|---|---|
| `tests/panel` | `admin.rs` (login, CSRF, assets, versions, unknown resources, panel access), `admin_shell.rs`, `admin_navigation.rs`, `admin_i18n.rs`, `admin_security.rs`, `admin_history.rs`, `admin_boot_check.rs` |
| `tests/staff` | `admin.rs` (users), `admin_layouts.rs` (tabs), `admin_conflicts.rs` (users), `admin_relation_managers.rs` (posts, reviews) |
| `tests/posts` | `admin.rs` (posts, bulk delete, pagination), `admin_fields.rs`, `admin_inputs.rs` (post fields), `admin_field_behaviour.rs`, `admin_reactivity.rs`, `admin_validation_rules.rs`, `admin_dependent_options.rs`, `admin_select_options.rs`, `admin_belongs_to_many.rs`, `admin_file_upload.rs`, `admin_rich_editor.rs`, `admin_columns.rs`, `admin_relationship_columns.rs`, `admin_search.rs`, `admin_table_filters.rs`, `admin_table_pagination.rs`, `admin_table_defaults.rs`, `admin_scoping.rs`, `admin_conflicts.rs` (posts), `admin_write_events.rs`, `admin_actions.rs`, `admin_action_modals.rs`, `admin_action_rate_limit.rs`, `admin_action_races.rs`, `admin_bulk_actions.rs`, `admin_infolists.rs`, `admin_relation_managers.rs` (tags) |
| `tests/taxonomy` | `admin.rs` (categories), `admin_field_behaviour.rs` (slug), the announcement cases of `admin_validation_rules.rs` (`unique_where`) |
| `tests/comments` | `admin_list_states.rs`, `admin_markdown_editor.rs` (comment body) |
| `tests/events` | `admin_inputs.rs` (meetup fields), `admin_repeaters.rs`, `admin_has_many_repeaters.rs`, `admin_action_items.rs` (record and bulk), `admin_custom_components.rs` (map picker), `admin_rich_editor.rs` (TipTap JSON) |
| `tests/audience` | `admin_builders.rs`, `admin_layouts.rs` (wizard and Precognition), `admin_markdown_editor.rs` (issue intro) |
| `tests/pages` | `admin_schema_pages.rs`, `admin_custom_components.rs` (page), `admin_action_items.rs` (page action) |

Each case is ported to the record where its feature now lives, under the role that gives its denial. A case whose feature is "not placed" moves to a crate unit test when no crate test covers it yet.

**Resources defined in tests** stay only as fixtures that the domain must not model, in the area crate that tests them:
- misuse that must fail at boot: `UnlabeledCategoryResource`, `UploadsResource` and `TopicResource` (slugs), `CategoryTreeResource` (a nullable cursor sort), `AssignedCategoryResource` (a modal's relationship select of a model without a resource);
- a hostile configuration that must not bypass the scope: `HandedPostResource` (a modal select's `default` and `dehydrate_state`);
- a race harness: `ContestedPostResource`, whose `authorize` writes as a concurrent user would;
- the security opt-outs of "Not placed", if a feature test needs one.

### E2E scenarios

Every scenario runs on `migrate:fresh --seed` alone, creates the records it changes under names unique to the run, and passes in any order on one seed.

| Scenario | On the new domain |
|---|---|
| `posts-table.mjs` | The posts table, on seeded posts; deletes only drafts it creates. |
| `reactivity.mjs`, `dependent-options.mjs`, `responsive-grid.mjs`, `field-behaviour.mjs` (Post canonical URL), `list-visits.mjs`, `action-modals.mjs`, `relation-managers.mjs`, `rich-editor.mjs` (Post `content`) | The post form, list and managers, renamed fields only. |
| `field-behaviour.mjs` (slug) | Category slug, unchanged. |
| `passwords.mjs`, `conflict-merge.mjs`, `tabs-and-wizard.mjs` (tabs) | The Staff form at `/admin/staff`, with vertical tabs. |
| `tabs-and-wizard.mjs` (wizard) | The Issue wizard. |
| `list-states.mjs` | Comments: tabs with badges, the remembered list query, the empty Spam tab after approving it, the post filter, the poll. |
| `markdown-editor.mjs` | Comment `body`. |
| `custom-components.mjs` | The Calendar page and the venue's map picker, column and entry. |
| `table-defaults.mjs`, `locale.mjs`, `panel-shell.mjs`, `accessibility.mjs` | Posts and Comments instead of Announcements; axe also on the Venue and Subscriber View pages, the Settings page, the Calendar and the Issue wizard. |

## Tasks

Wave 1 is T43.1. Wave 2 is T43.2–T43.6, one lane each. Wave 3 is T43.7 ‖ T43.8. `mod.rs` files take one line per lane, and T43.1 registers every resource and page in `src/admin/mod.rs` and every component in `public/build/halogen-extensions.js`, so wave 2 owns disjoint files. Each wave-2 lane also builds the P11, P13 and P14 rows of its area.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T43.1 | **Domain foundation.** The models, enums and policies of the role matrix; factories with role states; squashed migrations; the deterministic seed and its media; the panel definition (groups, branding, `theme_stylesheet`, `locale_with`, user menu, navigation item) with a minimal resource per model, so the panel boots; the asset module's registrations; `tests/support`. Deletes the old models, resources, actions, pages, components, migrations, `tests/admin*.rs` and `e2e/*.sql`; wave 2 ports the tests from `main`. | `rust/examples/demo/src/{models,policies}/**`, `src/listeners.rs`, `src/jobs.rs`, `src/admin/mod.rs`, `database/**`, `public/{css,avatars}/**`, `public/logo*.svg`, `public/build/halogen-extensions.js`, `tests/support/**` | done |
| T43.2 | **Staff and the panel.** The Staff resource (vertical tabs, password confirmation, avatar, beats, role), the Posts and Reviews managers, `RegenerateApiToken`, the shell and panel tests, the misuse fixtures, P13's bell and P14's profile, reset and verification on the demo. | `src/admin/resources/staff.rs`, `src/admin/relation_managers/{posts,reviews}.rs`, `src/admin/actions/regenerate_api_token.rs`, `resources/lang/**`, `tests/{staff,panel}/**` | done |
| T43.3 | **Posts.** The post resource, its infolist, `Publish`, `ChangeAuthor`, `PublishSelected`, `open_original`, the Tags manager, the posts header widget and the review notifications, with their tests. | `src/admin/resources/posts.rs`, `src/admin/actions/{publish,change_author,publish_selected,open_original}.rs`, `src/admin/relation_managers/tags.rs`, `tests/posts/**` | done |
| T43.4 | **Taxonomy and comments.** Categories, Tags and the Comments moderation queue (tabs, poll, filters, empty states, `Approve`, `MarkAsSpam` and their bulk group), with their tests. | `src/admin/resources/{categories,tags,comments}.rs`, `src/admin/actions/{approve,mark_as_spam}.rs`, `tests/{taxonomy,comments}/**` | done |
| T43.5 | **Events.** Meetups, agenda items and venues, the Meetups manager, `AddSpeakers` and `AddSpeakersToSelected`, `MapPicker`, `LocationColumn` and `LocationEntry` with their ts-rs props, the venue footer widget, with their tests. | `src/admin/resources/{meetups,agenda_items,venues}.rs`, `src/admin/relation_managers/meetups.rs`, `src/admin/actions/add_speakers.rs`, `src/admin/components/**`, `public/build/halogen/{map-picker,location}.js`, `resources/js/halogen/{map-picker,location}.gen.ts`, `tests/events/**` | done |
| T43.6 | **Audience, settings and the calendar.** Subscribers, Issues (wizard, builder, Markdown intro, `SendTestIssue`), `UnsubscribeSelected`, `SettingsPage` with `PurgeCache`, `SendTestEmail` and `InviteStaff`, `CalendarPage`, and the dashboard and subscribers widgets, with their tests. | `src/admin/resources/{subscribers,issues}.rs`, `src/admin/actions/{send_test_issue,unsubscribe_selected}.rs`, `src/admin/pages/**`, `src/admin/dashboard.rs`, `public/build/halogen/calendar.js`, `resources/js/halogen/calendar.gen.ts`, `tests/{audience,pages}/**` | done |
| T43.7 | **E2E on the seed.** Every scenario of the table above, with no SQL file, each passing alone and all in one run on one seed; axe on the new pages. | `rust/examples/demo/e2e/**` | done |
| T43.8 | **Docs and the coverage map.** `rust/examples/demo/README.md`: the domain, the logins, the layout of `src/admin` and `tests`, and the coverage map, copied from this spec and updated with what the lanes changed. The root README's demo paragraph; a pointer from `docs/getting-started.md` to the demo; the testing-halogen skill's test layout and E2E list. | `rust/examples/demo/README.md`, `README.md` (Contributing), `docs/getting-started.md`, `.agents/skills/testing-halogen/SKILL.md` | done |
| T43.9 | **Demo corrections from the v1 audit (UX-09–UX-12, PF-13).** Every foreign key and every filter or sort column indexed in the migrations, with indexes named in the coverage map; the Calendar as a month grid of posts and meetups with typed props and links; Halogen's formatter in NextMeetup, the chart axes and the Calendar; the Redirects render hook moved to where it helps; one collapsibility rule for the navigation groups. | `rust/examples/demo/database/migrations/**`, `rust/examples/demo/src/admin/{mod.rs,pages/calendar.rs,widgets/next_meetup.rs}`, `rust/examples/demo/public/build/halogen/**`, `rust/examples/demo/README.md` | done: the Redirects banner heads a post's edit page alone and lists that post's own old links (P65 T65.19) |
| T43.10 | **Coverage at the gate.** The coverage map has a row, or a line under "Not placed" with its reason, for each public builder, setter group and panel feature of Rust, Go and PHP, and each row's declaration and tests exist at the path that it gives. The three seeds write the same records, which every HTTP case and browser scenario reads. | `examples/forge/README.md`, `conformance/http/**`, `{rust,go,php}/examples/demo/**` | done: the empty PHP cells are the Permissions plugin's, which T78.45 fills, the spans', which PHP's panel doesn't write, and what a plugin reads of a user and an import, which no plugin reads in PHP |
| T43.11 | **A public address for a post.** The Forge's website has no route of a post (`src/routes/web.rs` serves the welcome page, the login, the verification and the subscriptions), so a post has no public URL beyond its signed preview, and the Issue's story block fills its URL only from a syndicated post's `canonical_url` (`fill_story` in `src/admin/resources/issues.rs`). A post's page on the website, or a site address in Settings with the post's slug, gives every published post its URL, which the story block then fills. Demo: the Issue's story block (`tests/audience/issues.rs`). | `rust/examples/demo/src/{routes,models,admin/resources/issues.rs}` | done: a public post's page at `/read/{publication}/{slug}`, under `/read` since the Go router refuses `/{publication}/posts/{slug}` beside the panels' `/admin/{tenant}/posts`, from its publication time through its last day (`Post::is_public`, which the website's comments check too), whose address the story block fills, with `tests/audience/issues.rs` |

## Acceptance

- Every row of the coverage map is implemented at the place it names, and `rust/examples/demo/README.md` carries the map.
- No model, resource, column, field or seed row exists only for a test: each one has a domain purpose stated in its doc comment, and the only resources defined in tests are the fixtures listed under "Feature tests".
- No policy reads an email address: `rg '@[a-z-]+\.test' rust/examples/demo/src` finds nothing.
- One migration per table and no `add_*` migration; two runs of `migrate:fresh --seed` give the same rows apart from timestamps.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo doc` and the frontend checks pass.
- Every E2E scenario passes on a fresh `migrate:fresh --seed` with no SQL file, and the whole set passes in one run on one seed.
- axe reports no serious or critical violation on the pages the accessibility scenario visits, in light and dark mode.
- The first load stays within the renderer's size-limit budgets (P38 T38.4), measured on the demo with its asset module.
- Each thing the magazine needs that Halogen can't do yet is recorded with its place in the demo, as AGENTS.md says: as a task of the phase that owns it, or under Backlog in `roadmap/README.md`. None is faked or worked around in the demo.

**Acceptance of the v1 audit additions**
- The posts list at the 1M bench runs no sequential scan for its comment counts (`EXPLAIN`).
- The coverage map has no row without a place or a reason.
