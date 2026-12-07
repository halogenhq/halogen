# P50: Resource structure and navigation

- **Status:** todo
- **Effort:** about 14 d (estimate)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 3.15, RES-01–RES-12)

- **Milestone:** M6
- **Depends on:** P8 (T8.7's page actions), P9 (managers), P22, P23 (T23.6's typed navigation), P34 (pages)
- **Priority:** must-v1
- **Goal:** the shapes a real panel needs beyond one list and one form per model: record sub-navigation, relation pages, clusters, nested and simple resources, custom record pages, configurable resources, and navigation that the host can build. Each one is typed: a page under a record receives the record, and a nested resource's routes and policies chain through its parent.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T50.1 | **Record pages and sub-navigation (RES-01, RES-06, RES-07).** `fn record_sub_navigation(pages)` on a resource lists View, Edit, relation pages and custom record pages, with `Panel::sub_navigation_position(..)` (start, end, top); resource pages declared in the resource (`#[halogen::page(resource = PostResource, record)]`) receive the typed record, are routed at `{resource}/{key}/{slug}` and authorized by the record's policy; additional typed Edit and View pages. Demo: the post's record pages View, Edit, Comments and Tags, and an "SEO preview" page; Staff "Contact details" as a second edit page. | `crates/halogen/src/{resource_url,page}.rs`, `crates/halogen-macros/src/{page,resource}.rs`, `crates/halogen/src/routes.rs`, `packages/react/src/components/sub-navigation.tsx` (new) | done |
| T50.2 | **Relation pages (RES-02).** A relation manager registered as its own record page at `{resource}/{key}/{relation}` (Filament's ManageRelatedRecords), with breadcrumbs, a sub-navigation item and the manager's actions. Demo: Meetups → Agenda; Post → Comments for moderators. | `crates/halogen/src/relation_manager.rs`, `crates/halogen/src/http/handlers/relation_pages.rs` (new), `packages/react/src/pages/Resources/Related.tsx` (new) | done |
| T50.3 | **Clusters (RES-03).** A typed `#[halogen::cluster]` that resources and pages join (`cluster = SettingsCluster`), giving one navigation item, a URL prefix, a breadcrumb and sub-navigation, plus `make:halogen-cluster`. Demo: Settings, Redirects and Check a link in an Administration cluster. | `crates/halogen/src/cluster.rs` (new), `crates/halogen-macros/src/cluster.rs` (new), `crates/halogen/src/navigation.rs`, `crates/halogen/src/console/make_cluster.rs` (new) | todo |
| T50.4 | **Nested resources (RES-04).** `#[halogen::resource(parent = MeetupResource, parent_relationship = AgendaItem::meetup)]`, routed at `/meetups/{meetup}/agenda-items/{key}`, scoped and authorized through the parent (a record outside its parent is a 404), with typed URL helpers. Demo: a meetup's agenda items, today a relation manager. | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/{resource_url,routes}.rs` | done |
| T50.5 | **Simple resources (RES-05).** `#[halogen::resource(simple)]`: the list hosts create and edit in modals or slide-overs, reusing the manager's modal form with Precognition, the version check and "create another", with no create or edit routes; `make:halogen-resource --simple`. Demo: Categories and Tags. | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/action/{create,edit}.rs`, `packages/react/src/pages/Resources/Index.tsx` | todo |
| T50.6 | **Configuration, titles and headings (RES-08–RES-10).** A resource or page registered twice with a configuration value (`Panel::resource(PostResource::with(config))`) that changes its slug, labels and scope, with `url_for(config)`; `fn record_title(&Model) -> String` sent with the record; per-page title, heading, subheading and breadcrumb overrides. Demo: "Archived posts" beside Posts; comments titled "Comment by {author} on {post}"; a subheading on the Posts list. | `crates/halogen-macros/src/{args,resource}.rs`, `crates/halogen/src/panel.rs`, `packages/core/src/record.ts`, `packages/react/src/pages/Resources/*.tsx` | todo |
| T50.7 | **Navigation structure (RES-11, RES-12).** Typed `navigation_parent_item`, `navigation_active_icon` on resources, pages and items; `Panel::navigation_using(\|builder, user\| ..)` and `without_navigation()`; `Panel::top_navigation()` on shadcn's NavigationMenu, and `without_topbar()`. Demo: Categories under Posts in Newsroom; the contributors' portal (P16) with top navigation. | `crates/halogen/src/navigation.rs`, `packages/react/src/components/{nav-main,top-navigation}.tsx` (top new), `packages/react/src/layouts/app-layout.tsx` | todo: `NavigationItem::resource` and `page`, `parent_item`, `active_icon`, `navigation_using` with `NavigationBuilder`, `without_navigation`, `top_navigation` on the NavigationMenu, `without_topbar`, their boot checks, the first paint and Categories under Posts are built, and the panel sends `sub_navigation_position` (T50.1's half in `panel.rs`); the macro arguments `navigation_parent_item` and `navigation_active_icon` on `#[halogen::resource]` and `#[halogen::page]` wait on the macros, which the items above stand in for, and the contributors' portal's top navigation on P16 |

**Design notes**
- **Typed, not stringly:** Filament's sub-navigation lists page classes, and nesting resolves the parent from the route at runtime. Halogen's record pages are generic over the record type, so a page that expects a `Post` can't be put under a `Meetup`, and a nested resource's parent key is the parent's route-key type.
- **One modal form:** simple resources and relation managers share one modal create and edit path, so the version check, Precognition and "create another" behave the same in both.

**Acceptance**
- A post's sub-navigation lists only the pages the user may open, and a forced URL to another gets 403 (feature test).
- An agenda item under the wrong meetup is a 404 (feature test).
- A simple resource has no create or edit route, and its modal save goes through the version check (feature test, E2E).
- A cluster's pages share its prefix and breadcrumb (E2E).

**D55 notes (Filament's specification, `docs/research/filament-spec-2026-12-05.md`)**
- **Parent context in every interface (S-PR-33).** T50.4's parent scope belongs to the nested resource's reads and writes, not only to its routes. P55 T55.8's tools and P59 T59.3's routes take the parent key as a required argument, check the parent's `view` first and answer not found for a record under another parent; a call without a parent is rejected, never read as "every parent".
- **Managers and relation pages reuse it (S-PR-34).** A relation manager or a T50.2 relation page over a relationship that a nested resource owns (`RelationManager::resource::<AgendaItemResource>()`) uses that resource's parent-scoped table, actions and policy instead of a relationship query of its own, so the Agenda manager on a meetup and `/meetups/{meetup}/agenda-items` show and do the same.

**Acceptance of the D55 notes**
- The Agenda manager and the nested list show the same items, and a forged agenda item of another meetup is a 404 from both and from `get-record` (feature tests).
