# The Forge in Go

The Forge is Halogen's reference app, a software magazine and its community, and it uses every feature where the magazine needs it. This is its Go edition, written with Laravel for Go and Halogen's Go module. It runs on the same domain and seed as the Rust edition in `rust/examples/demo`, so every HTTP case of `conformance/http` outside `smoke/` names the same records, keys, slugs and counts in both. Its admin panel holds what Halogen's Go edition can declare so far, and each wave of P70 adds to it until it matches the Rust edition.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, and the packages, which are the React renderer and the admin panel |
| `models` | The whole domain, as the Rust edition's models and enums: the staff (`User` with its `Role`, the titles each works for, the posts each writes and reviews, and the language and time zone each reads the panel in) and the titles (`Publication`); the newsroom's `Category`, `Tag`, `Post` (whose hooks keep its slug in step with its headline and leave its reviewer to an editor, and whose `Stage` and `Visibility` label, color and describe themselves) and `Comment`; the events desk's `Venue`, `Meetup` and `AgendaItem`; the audience desk's `Subscriber` and `Issue`; the `Setting` row, the website's `Redirect` and the lists' `SavedView`. `Slug` writes a slug the way Laravel's `Str::slug` does |
| `policies` | What each `Role` may do in the panel: with the posts and their publishing, the sections, the tags and the staff, and with the post form's fields, as the Rust edition's policies say it |
| `database/migrations` | Every table of the Rust edition, in its order and with its indexes: the domain's tables, the framework's sessions, cache, queue and workflow tables, Halogen's activity log, notifications, saved views, imported rows, collaborative drafts and discussions, and the search indexes on each engine |
| `database/seeders` | The seed: the Rust edition's rows in its order, with dates at fixed offsets from the day it runs |
| `admin` | The admin panel at `/admin`, with each title's pages under its slug, such as `/admin/forge`, its Vietnamese messages in `admin/lang/halogen/vi.json`, the same file as the Rust edition's, and the posts with their filters, tabs and actions, the sections, the tags, and the staff with the posts each writes and reviews |
| `tests` | The test client on the seed, with the fixed application key that the seed's encrypted columns decrypt under; the HTTP cases' runner in `tests/conformance`; the smoke tests of the resources in `tests/smoke`; and the feature tests by area, in `tests/panel`, `tests/posts`, `tests/taxonomy`, `tests/staff` and `tests/audience` |

## Logins

Every staff member logs in at `/admin/login` with the password `password` and opens the titles they work for, in their language and, for the board member in Berlin, their time zone. When a case names a role as its persona, the conformance runner acts as the first staff member who took that role.

| Name | Email | Role | Titles | Language | Time zone |
|---|---|---|---|---|---|
| Linh Tran | `test@example.com` | admin | every title, without a row | English | Hanoi's |
| Minh Nguyen | `editor@example.com` | editor | The Forge, The Anvil | Vietnamese | Hanoi's |
| An Pham | `author@example.com` | author | The Forge | English | Hanoi's |
| Bao Le | `contributor@example.com` | contributor | The Forge | Vietnamese | Hanoi's |
| Chi Vo | `moderator@example.com` | moderator | The Forge, The Anvil | Vietnamese | Hanoi's |
| Dung Hoang | `viewer@example.com` | viewer | The Forge, The Anvil | English | `Europe/Berlin` |
| Hai Do | `invited@example.com` | author, unverified | The Forge | English | Hanoi's |

The admin's and the editor's authenticator apps use the Rust edition's demo secrets, which the seed encrypts with the application's key.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, either in the environment or in `.env`. It can be a SQLite file, as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/halogen_demo`. Open `/admin` and sign in as a staff member, and the panel opens the first title they joined.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database. Each test gets a database of its own on The Forge's seed, which `laraveltest.SeedOnce` seeds once beside `RefreshDatabase`. The Anvil has sections and tags with The Forge's slugs, so a test that reads one by its slug names its title too.

The conformance runner in `tests/conformance` sends every case of `conformance/http` outside `smoke/` through `halogentest`'s runner, to the host of the application's URL, as a browser on the panel sends them. It acts as the seeded staff member who first took the case's persona (`halogentest.ActAsFirst`) and checks every page against the contract. `tests/conformance/known-missing.json` lists each case that the Go edition doesn't pass yet, with the phase that makes it pass. The runner skips a listed case while it fails, fails a listed case that passes, and fails every other case that doesn't pass.

The smoke tests in `tests/smoke` walk the posts, the sections and the tags with `halogentest.AssertResourceSmoke` under The Forge, the editor's default title: every sort, filter and tab of the list, the pages or the modals, a save, a delete and a create, as the editor, who runs them. Each refuses the staff what the policies deny them: the moderator and the viewer list the posts but write none, and the contributor and the viewer reach neither the sections nor the tags.

The feature tests sit in the area where their feature lives:

- `tests/panel` reads the panel in each staff member's language and time zone, and checks that the Vietnamese messages word every message of Halogen's.
- `tests/posts` reads the post form's layout, its defaults, its rules and its tags, as a contributor and as an editor or an admin. It saves a post published without a date, which goes out at once, and posts with their tags: the write events that name the tags, a save that the post's hooks refuse, which links nothing, and two saves from one version that change only the tags. Two of those saves run on a panel that the test adds beside the admin panel, without the panel's transactions and with a post's `updated_at` as its version, as a hostile configuration and a race need.
- `tests/posts` also runs the posts' actions through `halogentest`'s action calls and assertions: Publish from the version that the edit page showed, which a save since then refuses, and which moves the version itself, so a form opened before it is stale; the rows that offer Publish and Publish selected to an editor and hide them from a contributor; Publish selected's outcome on each selected post; precognitive runs of Delete, Publish and Publish selected, which validate the modal and change nothing; and Publish now's form state, sent as the browser's JSON. Each run's action event is asserted on Laravel's event fake. Two runs use a panel that the test adds beside the admin panel, without the panel's transactions, as a hostile configuration and a race need: an action beside the fee, which runs only for the admin who sees the fee, and a run that compares versions, which holds each selected post in a transaction of its own and runs once on a post that the selection names twice.
- `tests/taxonomy` creates sections whose names the top-level ones keep to themselves, with their accents, and moves sections in their tree, which refuses a section under itself at any depth.
- `tests/staff` runs the managers under a staff record through `halogentest.RelationManager` and reads their tables with `halogentest.ReadRelationManager`: the Posts tab, which loads its table when it shows and pages without counting, where a writer creates, edits and deletes their posts; a staff record that the user may not update, whose managers refuse every request; the Reviews tab, which keeps to the posts resource's scope, so that an author neither releases nor assigns a post outside it, and where only an editor assigns and releases reviews; the View page's read-only tables; the tabs' badges, which load after the page shows; and a post that a writer's record creates or renames, which takes no address that another post holds.
- `tests/audience` saves an issue whose send races the save, which finds the issue locked once it holds its row. It runs on a panel of contested issues that the test adds, as a race needs.

## Coverage map

### The domain and the seed

| Feature | Place | Why it belongs there |
|---|---|---|
| Every migration, in the Rust edition's order | `database/migrations` | The HTTP cases and the browser suite read the same tables in both editions |
| Engine-specific DDL (`unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, the redirects' binary collation on MySQL and MariaDB) | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do |
| A deterministic seed with the Rust edition's keys | `database/seeders` | A case names record keys, slugs and counts that hold in both editions |
| Laravel's slug rule | `models.Slug`, used by the seed and the post's hooks | `str.Slug` splits a word at an apostrophe or a dot, where `Str::slug` drops them (LG14) |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy left by an earlier run still decrypts in the next one |
| Discussions' rows keyed by their moment | `database/seeders/newsroom.go`, `audience.go` | The review and planning threads keep the Rust edition's ULIDs |
| A model hook that reads the acting user (`auth.ID`, then `auth.User`) and refuses the write with the policy's words, while the seed, which acts as no one, writes freely | `models.Post`'s `Creating` and `Updating`, which leave a post's reviewer to an editor; `tests/staff` | Writers see who reviews their post but never choose, through any form or manager |

### The panel

| Feature | Place | Why it belongs there |
|---|---|---|
| A panel that every staff member enters, with its login, logout and login throttle | `admin/panel.go`, `policies.ViewPanel` | The magazine's whole staff work in it |
| The user's name with their role, such as "An Pham (Author)" | `admin/panel.go` (`UserNameFunc`), `models.Role`'s `Label` | A screenshot of the user menu tells a section editor from a writer |
| Policies by `Role`, each holding every ability its resource's pages need | `policies` | A persona is a role, never an address, and no operation is open because its ability was left out |
| `Translations("vi", ..)`, embedded from `admin/lang/halogen/vi.json`, and `LocaleFunc` | The panel; `tests/panel` | The newsroom is in Hanoi: the panel speaks the staff member's `locale`, or else the first language of a guest's `Accept-Language`, through `language.ParseAcceptLanguage`, and a Vietnamese persona reads no English of Halogen's |
| The request's locale as its formatting locale (`panel.formattingLocale`), which every number, amount and date of the renderer takes | The post form's fee, which a staff member whose locale is `vi` reads as "2.500.000 ₫" and an English one as "₫2,500,000"; `tests/panel` | A fee is typed and read as the staff member's language writes it |
| `Timezone("Asia/Ho_Chi_Minh")`, `TimezoneFunc` | The panel, and Dung Hoang's `Europe/Berlin`; `tests/panel` | The posts' dates and the publication date's picker read in Hanoi time from any browser, while the board member in Berlin reads them in his own zone |
| `FormDefaults(halogen.NewFormDefaults().WithoutSeconds())` | The panel's date and time pickers, such as the post's publication date | Posts are scheduled to the minute |
| `DatabaseTransactions()` | The panel; `tests/posts` | Every write and every action's run commits with its hooks, its tags and its events, or not at all |
| Tenants: each title's pages under its slug, the titles a staff member works for, every title for an admin, and the first title they joined as the one the panel opens | `admin/panel.go`, `models.User`'s `Tenants`, `CanAccessTenant` and `DefaultTenant` | The publisher runs two titles, and a writer for one never reaches the other |
| Records owned by their title | `admin/posts.go`, `admin/categories.go`, `admin/tags.go` (`TenantOwnershipRelationship` on `publication_id`) | Each title has its own posts, sections and tags |
| Records shared by every title (`WithoutTenantScope`) | `admin/staff.go` | The publisher's staff work across its titles, so a staff member has one record whichever title the panel shows |
| Simple resources, created and edited in the list's modal | `admin/tags.go`, `admin/categories.go` | A tag is a name and its hashtag, and a section is a name, its slug, its parent and its accent, so neither needs a page of its own |
| A record title attribute (`RecordTitleAttribute`) | the sections', the tags' and the staff's names, and the posts' headlines | Editors call a section, a tag or a colleague by name and a post by its headline, so its card, its messages and a bulk run's outcomes do too |
| A resource's own slug and labels (`Slug`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel`) | the staff, at `/staff`, each a "staff member" | The magazine speaks of its staff, never of users |
| Unique fields, unique within the title | the tag's name and handle, the section's slug | Two tags with one name, or two sections at one URL, would confuse the title's website, and another title may use the same words |
| A unique rule over the rows that a callback keeps, with its own message (`UniqueWhere`, `ValidationMessage(form.RuleKindUnique, ..)`) | the section's name, unique among the top-level sections; `tests/taxonomy` | News › Releases and Events › Releases share a name, and two top-level sections may not |
| A field derived from another, with its own rules | the tag's handle, from its name in lowercase, `alpha_num`; the section's slug, from its name, with its pattern and `NotOneOf` the website's reserved paths; the post's SEO title, a copy of its headline until edited | Editors paste the handle as a hashtag, the slug is the section's URL, and the SEO title follows the headline unless an editor writes one for search engines |
| Live validation over Precognition (`LiveValidation`), and a precognitive request that validates the fields its `Precognition-Validate-Only` names and writes nothing | the section's slug; the case `precognition/validate-only` | A taken slug shows its error as the editor leaves the field, through one request that writes nothing, before the name is typed |
| A tree select of the record's own model that leaves the record out with the records under it (`NewTreeSelect`, `IgnoreRecord`), and the save's check, with the tree's rows locked, that refuses the record and any record under it | the section's parent; `tests/taxonomy` | Sections nest, and a section under itself, however deep, would close a loop out of the tree that two editors moving sections at once could otherwise make |
| `ColorPicker`, `Swatches` | the section's accent; `tests/taxonomy` | The section's accent on the website, picked from the theme's palette or typed, and refused unless it is a hex color |
| A copyable column with a prefix | the tags' handle, `#` | Editors copy the hashtag into a social post |
| A count column, sortable by the count (`NewCountTextColumn`, with `PostsCount` and `CommentsCount` tagged `model:"count"`) | the tags', the sections' and the staff's Posts, and the posts' Comments | An editor sees which topics and sections hold the most posts, and which sit empty, which colleagues write the most, and which posts readers discuss |
| A badge column with its values' labels (`Badge`, `Labels`) | the staff's role | A role reads as the masthead names it |
| The posts' query scope | `admin/posts.go` (`QueryFunc`) | A writer reaches only their own posts, and anyone else's post is a 404 to them |
| The staff's query scope, and a policy whose every denial says why | `admin/staff.go` (`QueryFunc`), `policies/staff.go` | A writer reaches their own record alone, a moderator has no staff list, and an editor edits anyone but an admin |
| A create that the policy refuses everyone | the staff, `policies.InviteStaff` | Staff join by an invitation that sets their own password, which the Go edition doesn't send yet, so no one adds a colleague from the panel |
| A delete that a hook refuses with a conflict's message (`BeforeDelete`) | the staff's `handedOver` | A staff member's posts go with them, so their posts are handed over first |
| Hooks that change the values a create and a save write (`MutateBeforeCreate`, `MutateBeforeSave`, `FormData`) | the post's `publishNow`; `tests/posts` | A post that an editor publishes without a date goes out at once |
| Hooks after a create and a save (`AfterCreate`, `AfterSave`), whose refusal rolls the write back | the post's `uniqueSlug`; `tests/posts` | The post's model hooks derive its slug from its headline as they write, so only the saved post tells whether another post of the title has the address |
| A form locked for a reason (`FormLockedFunc`), checked again on the record that the save reads with its row locked | the contested issues of `tests/audience`, a race fixture, until the issues resource places it | A send that races a save finds the issue locked before the save writes over a sent issue |
| A default sort of two levels (`DefaultSortBy`, `NewSort`) | the posts, by stage, then the newest published | An editor reads the list in the workflow's stages, the latest first within each |
| Version tokens and the conflict flash | `admin/posts.go` (`Version` on `lock_version`) | An editor and a writer co-edit a post, and neither overwrites the other's save |
| A ternary filter, a multiple select filter, and relationship select filters whose options keep to the related resource's scope, one preloaded with an option for no record (`NewRelationshipSelectFilter`, `Preload`, `EmptyOption`) | the posts' published, stage, author and section filters; the case `lists/filters` | Editors list the drafts, what is live, a writer's posts or a section's, and the posts that no section holds yet |
| Query filters: a toggle, a ternary over a relationship, and a form of their own with its chips, each chip clearing its field (`NewQueryFilter`, `Toggle`, `QueryFunc`, `NewQueryTernaryFilter`, `Schema`, `QueryWithFunc`, `IndicatorsFunc`) | the posts' My posts, Has comments and Reading time; the case `lists/query-filters` | A writer finds their own posts, an editor the posts that readers answered or that still wait on a first comment, and a short read for the newsletter |
| Tabs that narrow the list by a filter, a constraint or a query, with their counts in a deferred prop (`NewTab`, `Filter`, `Constraint` with `table.IsNull`, `QueryFunc`, `BadgeCount`, `BadgeColor`) | the posts' All, Needs review and Scheduled; the case `lists/tab-counts` | The editors' queue is the posts in review that no editor took on yet, and the week's plan is the posts still to go out |
| Relationship columns, sortable and searchable through a belongs-to relation (`NewRelationshipTextColumn`, `Placeholder`) | the posts' author and section | An editor reads and finds a post by its writer, and sees which posts no section holds |
| The posts' list, by key, headline, slug, stage, author, section, dates and comments | `admin/posts.go` | The list cases sort, search and page it |
| The smoke test of a resource (`halogentest.AssertResourceSmoke`) | `tests/smoke`: the posts, run by an editor, whose writes a moderator and a viewer are refused, and the sections and the tags, run by an editor and refused to a contributor and a viewer | Each resource that the staff run from its own pages is walked through by the `Role` that runs it, and kept from the `Role`s that its policy keeps out |

### The posts' actions

| Feature | Place | Why it belongs there |
|---|---|---|
| A record action as a type, with an icon, a color, a confirmation and a modal's field, shown on the records that a function keeps (`action.NewRecordAction`, `Schema`, `VisibleFunc`) | Publish, on each unpublished post's row and in the header of its edit and View pages, with its "Publish at" picker; the case `actions/record-action`, `tests/posts` | An editor publishes a writer's post at once, or at the time the modal sets |
| An action that the policy authorizes for each record, hidden from a user it denies, whose run answers the policy's own words | Publish (`policies.PublishPost`); the case `actions/denied-action`, `tests/posts` | An editor publishes any post and an author their own, while a contributor's post waits for an editor |
| A run from the version that the page showed (`RequiresVersion`), refused once a save has moved it, and a run that moves the version as a save does (`db.Raw("lock_version + 1")`) | Publish and Publish selected; `tests/posts` | An editor publishes the post they reviewed, never a version that its writer changed since, and a writer's form opened before the publish can't undo it |
| A precognitive run, which validates the modal's input and runs nothing, the built-in Delete included | Publish's "Publish at", Publish selected and Delete; `tests/posts` | The modal shows its errors as the editor fills it, and a check never publishes or deletes a post |
| A toast that stays until the user closes it (`Notification.Persistent`) | Publish's "Published.", with the post's headline | The editor reads which post went out before moving on |
| A bulk action that authorizes and runs on each selected record once, in its own transaction, which holds the record's row while it compares the version whatever the panel's transactions, skips a record with a reason, and reports each record's outcome (`action.NewBulkAction`, `action.Skip`, the flash's `bulkOutcome`) | Publish selected, in the posts' toolbar; the case `actions/bulk-action`, `tests/posts` | An editor publishes the ready posts of a selection, and the toast says how many were skipped |
| A rate limit on an action's runs (`RateLimit(rate.PerMinute(10))`) | Publish selected | Publishing many posts at once is rare, and a stuck button mustn't flood the website |
| A URL action on the records that have a URL, opened in a new tab (`action.NewURLAction`, `URLFunc`, `OpenURLInNewTab`) | Open original, on the syndicated posts that the import gave a canonical URL, in their row's menu and their pages' headers; the case `actions/url-action` | An editor checks the original of a partner's article |
| A group of actions in a row's menu (`action.NewActionGroup`) | Open original, Edit and Delete on each post's row | The rarer actions stay a click away, beside the row's Publish |
| The built-in Edit, View, Delete and bulk Delete (`action.NewEditAction`, `NewViewAction`, `NewDeleteAction`, `NewDeleteBulkAction`), authorized by the resource's policy | The posts' rows, toolbar and pages (`policies.DeletePost`) | A writer deletes an unpublished post of their own, and an editor any unpublished post |
| A form action in a section's header that sets fields of the form's state (`action.NewFormAction`, `Section.HeaderActions`, `form.State.Set`) | Publish now, beside the post form's Publishing heading | An author or an editor turns Published on and dates it now in one click, and the save publishes the post |

### The staff's relation managers

| Feature | Place | Why it belongs there |
|---|---|---|
| A relation manager per relation, as a tab under the owner's edit page (`halogen.NewRelationManager`, `Resource.RelationManagers`), whose table loads when its tab shows, through a partial reload of its own prop, or with the page when a link opens the tab (`?relation=posts`), its state under its own namespace (`posts[search]`) | `admin/staff.go`'s `StaffPosts` and `Reviews`; `tests/staff` | An editor reads a writer's work and their reviews from the writer's record, without a list of their own |
| The owner authorized as its page authorizes it: `Update` on the edit page, `View` on the View page, whose managers only read | the staff record's tabs; the case `relation-managers/owner-policy`, `tests/staff` | An editor manages a writer's posts and reviews, never an admin's, and a viewer reads a colleague's work without changing it |
| The related resource's scope and policy over every row, create, link and unlink, a record outside the scope refused as invalid | the Posts and Reviews tabs; the case `relation-managers/related-scope`, `tests/staff` | A staff record shows only the posts that the posts resource lets the user reach, of the title the panel shows |
| A manager's icon, its badge counted after the page shows (`BadgeFunc`, the deferred `relationManagerBadges`) and its tab shown for the owner that a function keeps (`VisibleFunc`) | Posts, `newspaper`, with the post count, for writers and editors; Reviews, `clipboard-check`, with the drafts that await review in the warning color, "Awaiting review" | A moderator or a viewer writes nothing, so their record has no Posts tab, and an editor sees how many drafts wait on a reviewer |
| A create from the manager that relates the record to its owner, with the manager's own form and table, paged by previous and next (`SimplePaginate`), and rows that run a host's action | Posts: headline, stage, section and tags; Edit, Publish and Delete | A post created on a writer's record is theirs, and an editor publishes it from there |
| Associate and Dissociate on a has-many relation (`action.NewAssociateAction` with `QueryFunc`, `action.NewDissociateAction`), a manager's own label, a cursor-paged table, a relationship column and the View modal | Reviews: unpublished posts only, with their author; View and Dissociate | An editor assigns a draft to a reviewer and releases it, and a published post awaits no review |
| Hooks on a manager's own writes (`RelationManager`'s `AfterCreate` and `AfterSave`), since the related resource's hooks don't run there | Posts: the posts' `uniqueSlug`; `tests/staff` | A post written from a writer's record takes no address that another post of the title holds, as a post written from the posts list doesn't |

### The post form

| Feature | Place | Why it belongs there |
|---|---|---|
| `NewFlex().From(schema.ContainerSize3XL)`, `WithoutGrow` on a `Group` | the post form: its Content section beside the Publishing and Search engines aside once the form has 48 rem, and under it in a narrower form; `tests/posts` | A writer writes in a column of a readable measure, with when and where the post runs kept in view |
| `Form.TableOfContents` | the post form | An article's form is long, and its sections are a click away |
| `Section`, `Description`, `Icon`, `Compact`, `Collapsible` | the post's "Publishing" | When and to whom readers see the post sit together in the aside, which an editor folds away while writing |
| `Section.Collapsed` | the post's "Search engines" (`seo_title`, `canonical_url`) | Writers seldom open it |
| `Grid`, whose default two columns start at `md`, where each keeps 14 rem | the post's stage and tags, and its category and subcategory, side by side once the Content section has 28 rem, and stacked in a narrower one | A writer sets the stage beside the tags and the section beside its subsection |
| `ToggleButtons`, `EnumOptions`, `Colors`, `Icons`, `Grouped`, `Default` | the post's stage, whose colors and icons come from `models.Stage`; `tests/posts` | A post's stage keeps one color and one icon wherever it shows, and a new post starts as a draft |
| `NewBelongsToManySelect`, whose options the tags resource searches within its scope | the post's tags; `tests/posts` | The tags sync in the save's transaction, and its write event names them; a contributor, who can't list the tags, keeps or removes the ones an editor chose but adds none |
| `Textarea`, `Rows`, `Autosize`, `MaxLength`, `RequiredIf(&p.Stage, models.StageReady)`, `BelowContent(form.NewCharacterCountSlot())`, `ColumnSpanFull` | the post's excerpt; `tests/posts` | A post can't be ready to publish without its teaser, and the writer sees how much of the teaser's room is left as they type |
| `Radio`, `EnumOptions`, `Descriptions`, `Inline`, `Default` | the post's visibility, described by `models.Visibility`; `tests/posts` | Three choices, each with who reads the post, and a new post is public |
| `Radio.Boolean` | the post's comments, "Comments", open by default; `tests/posts` | Readers comment unless an editor closes the thread |
| A value that a create writes for the user, whatever the request sends (`Hidden`'s `FillOnCreateFunc`), beside a read-only select of the same column that the create page hides | the post's author | A new post is the creating staff member's, and the edit page shows whose it is without letting anyone change it |
| A relationship select within its related resource's scope, whose forged choice of another title's record is a validation error | the post's category; the case `protected-state/relationship-scope` | A post files under a section of its own title, never under the other title's section of the same name |
| A select whose options follow another field's value, its choice checked again on the save (`OptionsFunc` over `&p.CategoryID`, with `halogen.TenantKey`) | the post's subcategory | The subsection belongs to the chosen section, within the request's title |
| A field that a policy's ability hides (`VisibleFor`): left out of the form, the record and the write | the fee (`policies.ViewFee`, admins) and the featured flag (`policies.FeaturePosts`, editors); the case `protected-state/forged-values`, `tests/posts` | Only an admin sees what the magazine pays a writer, and featuring a post is the editors' call |
| A field that a policy's ability locks (`EditableFor`): read-only on the form, never written | the category and subcategory (`policies.ViewAnyCategories`), the published flag and its date (`policies.PublishPosts`); the case `protected-state/forged-values`, `tests/posts` | A contributor sees where their draft is filed and whether it is out, and an editor files and publishes it |
| A field that an expression shows (`VisibleWhen`), never written while it is hidden | the publication date, while the post is published; the case `protected-state/hidden-by-expression` | A draft has no publication date, whatever a save sends |
| A disabled field with a Markdown hint in a color, its icon and the icon's tooltip | the canonical URL, "Set on **import**" in the info color, with a lock | Only the posts import sets the original's URL, and a writer who wonders why the field is locked reads the reason beside it |
| Number inputs with bounds and a suffix, and a money input | the reading time ("min"), the fee in đồng | A reading time is between one minute and ten hours, and a fee is never negative |
| A toggle with icons and a color, a date and time picker with a minimum, a date picker, and checkboxes and inputs with helper text | the published flag, its date from the magazine's first issue, the last day shown, the featured flag and the fee | Each says what it changes where the editor sets it |

### Not placed

These are what the Rust edition's panel has and the Go edition doesn't place yet, each with the place it lands in and the task that brings it:

- **The tenant menu and the tenant's name in the shared props**: `admin/panel.go`, T70.38.
- **Navigation without an item** (the tags, which editors curate from a post), **and the staff's navigation icon and group**: `admin/tags.go` and `admin/staff.go`, T70.15.
- **The Newsroom catalog** (`Catalog` with the dashboard filter's "Ngày" and the global search's details): `admin/panel.go`, with the dashboard (T70.17) and the global search (T70.33) that word them.
- **A column's, filter's and tab's label from an application's catalog** (the `Portal` catalog's Title, Stage and Updated on the contributors' drafts): the contributors' portal at `/write`, a panel of its own, T70.38.
- **The staff's global search** by name and email: `admin/staff.go`, T70.33.
- **The posts' fee column and the Writer fees widget**, which read the fee in the staff member's formatting locale: `admin/posts.go`, T70.10, and the dashboard, T70.17.
- **The staff list's avatars, fees and average reading time** (an image column, a sum column that a policy's ability shows, and an average column with a wrapped header): `admin/staff.go`, T70.13 for the image column and T70.10 for a column's `VisibleFor` and `WrapHeader`.
- **The staff form's vertical tabs, the role select that only an admin edits, the time zone select and the staff record's own pages** (contact details and access, in its sub-navigation): `admin/staff.go`, the layouts' and fields' tasks of P70 and T70.29.
- **A colleague added from the staff list as an invitation** (a create that the resource replaces, as the Rust edition's `create_record`, and the invitation that sets the member's own password), so `policies.InviteStaff` refuses every create, and with it **the staff's smoke test**, which runs as a member whom the policy allows every ability: `admin/staff.go` and `tests/smoke`, with a replaced create and P51's invitations.
- **The posts' Comments and Tags relation pages** (the post's comments, moderated from its page, and its tags, attached, detached and created with a create that reuses a tag of the same handle or name): `admin/posts.go`, with relation pages, T70.29.
- **The reindex that every save of a post starts** (`ReindexPost`, which writes its entry in the post's history): the post's `AfterSave`, with the activity log, T70.33.
- **The post's reviewer field** (`QueryFunc` over verified staff, `SearchableColumns`, `OptionLabelFunc`, shown while the post is in review or ready), whose options the staff resource scopes: `admin/posts.go`, T70.5.
- **A new tag from the post's tags select** (`CreateOptionForm`): `admin/posts.go`, T70.5.
- **The posts' other actions**: Submit for review, the Editorial group's Feature and Copy category to the selected posts, Preview post, Add comment, Schedule post as Publish's extra footer action, Publish's key binding and its modal's description that names the post, and Change author over the staff: `admin/posts.go`, with the rest of T70.9 (selection actions, footer actions, key bindings and a modal's description over the record).
- **Publish's "View post" button and the author's notification** (a toast's actions, and a database notification with its broadcast): `admin/posts.go`, T70.18.
- **The posts' import, export and partner feed** (the list's header actions, the toolbar's export and the feed's sync): `admin/posts.go`, T70.19 and the resource actions of T70.9.
- **The post's content** (the rich editor, its toolbar, attachments, custom blocks, mentions and collaboration): `admin/posts.go`, T70.14 and T70.37.
- **The post's cover and its licence** (`FileUpload`, and `Checkbox.Accepted` while a cover is set): `admin/posts.go`, T70.13.
- **The post's created date and word count as entries in its form**: `admin/posts.go`, T70.15.
- **A post that opens with its reading time estimated from its word count** (`MutateBeforeFill`): `admin/posts.go`, with the post's content, T70.14.
- **A deleted post's licensed cover leaving the private disk** (`AfterDelete`): `admin/posts.go`, with the cover, T70.13.
- **A sent issue's locked form** (`FormLockedFunc`, and an edit page with no Save while it holds): the issues resource, with its wave of P70, which takes the place of `tests/audience`'s race fixture.
- **A live field that the server fills** (`AfterStateUpdated`, a meetup's capacity from its venue): the meetups resource, T70.42.
- **A field's default computed for the user** (`DefaultFunc`, an issue's send time on the next Monday morning): the issues resource, T70.42.
- **A resource that opts out of the panel's transactions** (`WithoutDatabaseTransactions`: the subscribers, whose `AfterCreate` sends the double opt-in mail, which mustn't wait on a transaction): the subscribers resource, with its wave of P70.
- **The smoke tests of the resources to come**: `tests/smoke`, each resource with its wave of P70.
- **The comments, venues, meetups, subscribers, issues, settings and redirects resources**, with their policies and the venues' Meetups manager: their waves of P70.
- **The seed's media files** (avatars, the logo, covers, venue photos, slides): the rows name their paths, and the files come with uploads, T70.13.
- **The AI tables and Bao Le's forgotten access token** (`halogen_oauth_*`, `halogen_access_tokens`): P54 and P55, after 1.0.

The Rust edition places no rules that depend on the user and the record, since every rule of the magazine holds for everyone, and neither does this one: a resource's `RulesFunc` is covered by the module's own tests.
