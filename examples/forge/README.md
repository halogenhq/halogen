# The Forge

The Forge is a software magazine and Halogen's reference application. Its staff work in a panel at `/admin` and its writers in a portal at `/write`. Try it at [demo.halogenhq.dev](https://demo.halogenhq.dev).

There is one Forge in each language: [Laravel PHP](../../php/examples/demo/README.md), [Laravel Rust](../../rust/examples/demo/README.md) and [Laravel Go](../../go/examples/demo/README.md). They share a domain, a seed and the files in this directory. The [coverage map](coverage-map.md) says where the magazine uses each feature and why.

## Run it

The seed empties the database that you name. Each Forge's README has its options, its layout and its tests.

**PHP**, on SQLite:

```sh
cd php/examples/demo
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan storage:link
php artisan migrate:fresh --seed
php artisan serve --port=8071
```

**Rust**, on the PostgreSQL database that `.env` names:

```sh
cd rust/examples/demo
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

**Go**, on SQLite:

```sh
cd go/examples/demo
cp .env.example .env
laravel key:generate
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve --port=8001
```

Open `/admin` on that port and log in with one of the [accounts](#logins). `FORGE_RENDERER` picks what draws the panels: `react`, the default, `vue` or `svelte`.

Start with **Posts**: open a draft, send it to review and publish it. Then approve a comment from the dashboard, open the meetups' calendar, and log in as another role to see what changes.

## Logins

Every seeded account has the password `password`. Admins and editors also need a second factor. Its setup keys for an authenticator app are in each Forge's staff seeder, such as `rust/examples/demo/database/seeders/staff.rs`. The admin can use the recovery code `forgeadmin-singlecode` instead.

| Email | Name | Role | Titles | Language | Time zone |
|---|---|---|---|---|---|
| `test@example.com` | Linh Tran | Admin | Every title | English | Hanoi |
| `editor@example.com` | Minh Nguyen | Editor | The Forge and The Anvil | Vietnamese | Hanoi |
| `author@example.com` | An Pham | Author | The Forge | English | Hanoi |
| `contributor@example.com` | Bao Le | Contributor | The Forge | Vietnamese | Hanoi |
| `moderator@example.com` | Chi Vo | Moderator | The Forge and The Anvil | Vietnamese | Hanoi |
| `viewer@example.com` | Dung Hoang | Viewer | The Forge and The Anvil | English | Berlin |
| `invited@example.com` | Hai Do | Author who hasn't verified their address | The Forge | English | Hanoi |

## The domain

Policies read a staff member's `Role`. The Permissions plugin can narrow a role further in each title.

| Role | Who | What they do |
|---|---|---|
| Admin | Editor-in-chief and publisher | Everything an editor does. Sets writers' fees, invites and deletes staff, changes roles, resets second factors and deletes comments for good. |
| Editor | Section editors | Manages posts, sections, tags, issues and settings. Publishes and features posts, assigns reviewers and restores comments. |
| Author | Staff writers | Writes and publishes their own posts, and edits their own staff record. Can't change a post once it's live. |
| Contributor | Freelance writers | Writes their own posts, which an editor publishes. Can't open a post's View page or the lists of sections and tags. |
| Moderator | Community managers | Manages comments, meetups, venues and subscribers. Can't write posts, restore a comment or delete one for good. |
| Viewer | Board and analysts | Reads the magazine, without the subscribers, the venues' door codes or the activity log. |

A few rules hold for everyone:

- You can't delete a member of staff who still has posts, or your own account in the newsroom.
- You unpublish a post before you delete it. A renamed post keeps its old link.
- A deleted comment leaves the site and waits in the trash.
- A confirmed slot stays on the programme, and so does its meetup.

### The publisher's titles

The publisher has two titles. The Forge covers software. The Anvil covers hardware and the code it runs. Each has its own posts, comments, sections, tags, issues and subscribers: compare `/admin/forge/posts` with `/admin/anvil/posts`. They share the staff, meetups, venues, article images and redirects.

Writers work for one title. The editor, the moderator and the board work for both. Admins can open every title.

### The panel's pages

| Desk | Pages |
|---|---|
| Newsroom | Posts, Categories, Archived posts, New post, Comments and Media. A post links to its Comments, Tags and SEO preview |
| Events | Meetups and Venues, with the Tags plugin's Topics and the Media library plugin's Photos |
| Audience | The community team's Overview, Subscribers and Issues |
| Administration | Staff, Backups, Roles, Documents, Website, Health, Operations, Analytics, Activity and Search Console. Website holds Settings, Redirects and Missing pages. Operations holds Queues, Failed jobs, Finished jobs, Batches, Workflows, Schedule, Tasks, Feature flags, Webhooks, Deliveries and Received calls |

You see only the pages that your role may open. On **Roles**, Linh narrows what a role may do. The seed has her take Activity from the viewers.

### The contributors' portal

Writers pitch and draft at `/write`, in Vietnamese or English. A freelancer signs up at `/write/register`, verifies their address and waits for an editor to add them to a title. The portal opens on their drafts and also lists the meetups, with their calendar. From their profile, a writer can create a token for an AI client that reads their drafts.

### The seed

The seed writes the same records in the same order in every language. Dates count back from the day you run it, except for the readers of 2024, the launch year.

- The Forge has 60 posts, half of them published, and 150 comments, 40 of them pending.
- Its newsroom has a review discussion on a post and one on an issue, two saved views, redirects for three renamed posts and the writers' guide, two addresses that readers missed, and two unused photos in Media.
- Four venues host eight meetups, three of them still to come. The first venue's caretaker signed that the room was returned in good order.
- The Forge has 500 subscribers and six issues. The Anvil has six posts, 60 subscribers and two issues.
- The activity log holds what the staff did in the last week, 23 entries of four colleagues over both titles. The newest entry of a field says what its record holds.
- The Forge has two syndication partners, one of them off after its site was down, and The Anvil one. The newsletter's provider reported two readers whose mail came back.
- Bao has an access token that he forgot, for an admin to revoke.
- An may share a preview of a draft, which a feature flag opens to one writer at a time.

## What this directory holds

| Path | What it holds | How a Forge takes it |
|---|---|---|
| `frontend` | The magazine's own components and theme for each renderer, with the build of all three in `dist` | `public/build` links to `dist` |
| `schemas` | A JSON Schema of each component's props, with its TypeScript | Its tests read them |
| `lang/vi.json` | The magazine's own words in Vietnamese, by their English text | A link in PHP and Rust, CI's copy in Go |
| `lang/overrides` | What the magazine calls its columns, and its wording of Halogen's messages | In place in PHP and Rust, CI's copy in Go |
| `media` | The seed's pictures and slides | In place in PHP and Rust, a copy in Go |
| `public` | The logos, the icons and the picture of a member without one | A link to each file |
| `theme/theme.css` | The house style of both panels | A copy in `themes/forge/dist` |
| `plugins/headline-notice` | The Headline notice plugin's element, stylesheet, props' schema and words | Copies in `plugins/headline-notice` |

[`scripts/copies.json`](../../scripts/copies.json) lists each copy. After you change the media, the house style or the plugin, write its copies from the repository's root, as in `node scripts/copies.mjs copy examples/forge/theme`.

## Building the frontend

You need Node 26 or later. Run these at the repository's root, then rebuild the application:

```sh
npm ci
npm run copies
```

`npm run copies` builds the renderers and this frontend, and writes every copy that CI commits. Run `npm run copies:restore` before you commit your sources.

To build this frontend alone, run `npm run build --workspace halogen-forge`. It writes `dist`, which each Forge serves at `/build`: React's files at the top, Vue's in `vue` and Svelte's in `svelte`.

- `<renderer>/theme.css` imports the renderer's stylesheet and compiles the components' utilities into `halogen/theme.css`.
- `<renderer>/halogen-extensions.ts` builds the module in `halogen-extensions`. It registers the next meetup.

After you change a schema in `schemas`, run `npm run props:types` to write its TypeScript.

## Running the browser scenarios

[Playwright](https://playwright.dev) drives a Forge from `conformance/browser`, with one `*.spec.ts` for each group of scenarios. Give the Forge an `.env` with an application key, start Docker, and name a database that the suite can empty.

Prepare the Forge that you want to test:

| Forge | Prepare it | `HALOGEN_LANGUAGE` |
|---|---|---|
| Rust | `cargo build -p halogen-demo` in `rust` | `rust`, the default |
| Go | `go build` in `go/examples/demo` | `go` |
| PHP | `composer install` in `php/examples/demo` | `php` |

Then run the suite:

```sh
npm ci
cd conformance/browser
npx playwright install chromium
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_e2e
npx playwright test
```

| To | Run |
|---|---|
| Run one file | `npx playwright test reactivity` |
| Test another Forge | `HALOGEN_LANGUAGE=go npx playwright test` |
| Draw with another renderer | `FORGE_RENDERER=vue npx playwright test` |
| Use another port | `E2E_PORT=8011 npx playwright test` |
| Measure the pages | `npm run trace` |

- The suite seeds once and signs each persona in once. Scenarios create the records that they change.
- The Forge listens on `E2E_PORT`, 8001 by default, and Reverb 2,000 ports above it. Docker runs WebKit and Firefox in Playwright's Linux image, 1,000 ports above it.
- A second Forge renders its pages on the server, on the next port. The suite prepares its Node process with `halogen:ssr` and starts it on port 13714, so run one suite at a time.
- To test a Forge that already runs, set `BASE_URL`, and `SERVER_LOG` to the file that holds its stderr. It needs a fresh seed. The server rendering scenarios don't run then.
- `npm run trace` measures the dashboard, the posts list and a post's form on a seed of its own, with and without server rendering. It needs no Docker, and writes `test-results/trace-<language>.json`.

A pull request that changes what the Rust Forge sends to the browser runs the scenarios in Chromium, with the renderers that its paths pick. The night runs them on every Forge with every renderer, with the trace, and the layout's in WebKit and Firefox too.

## Coverage map

[The coverage map](coverage-map.md) says where the magazine uses each feature and why, with a link to its docs. It ends with what waits on a feature.
