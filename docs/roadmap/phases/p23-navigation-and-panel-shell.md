# P23: Navigation, branding and panel shell

- **Status:** todo
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** R2, R4
- **Priority:** must-v1 for groups and the server-side theme (the theme may slip to should-v1 if the gate slips); should-v1 for the rest

| Task | Scope | Owns | Status |
|---|---|---|---|
| T23.1 | Navigation:<br>- `navigation_group = "Shop"` and `navigation_sort = 2` macro args;<br>- `Panel::navigation_groups([NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible()])`;<br>- an optional async `navigation_badge(user) -> Option<Badge>` sent as `inertia::defer`;<br>- `Panel::navigation_item(NavigationItem::new(..).url(..).group(..).visible(ability))`;<br>- `#[halogen::resource(navigation = false)]`.<br>Source: `F5/docs/06-navigation/01-overview.md:83-476`. | `crates/halogen/src/navigation.rs` (new), `crates/halogen-macros/src/args.rs`, `packages/react/src/components/nav-main.tsx` | todo |
| T23.2 | Branding:<br>- `brand_logo`, `dark_mode_brand_logo` (Filament's `darkModeBrandLogo`), `brand_logo_height`, `favicon`;<br>- `Panel::colors(Colors::new().primary(..))` emitted as a `<style>` overriding shadcn tokens under `:root` and `.dark` (`UI/apps/v4/content/docs/(root)/theming.mdx:39-92`);<br>- `Panel::theme_stylesheet(url)`.<br>Deriving a full palette from one brand color is later work. | `crates/halogen/src/panel.rs` (branding), `crates/halogen/resources/views/app.html`, `packages/react/src/components/app-sidebar.tsx`, `packages/react/src/layouts/auth-layout.tsx` | done |
| T23.3 | Shell behaviour:<br>- `Panel::unsaved_changes_alerts()` (Inertia `before` event plus `beforeunload`, from the R4 `isDirty`);<br>- non-GET 404 and 5xx become an error toast plus `Redirect::back()` instead of replacing the page;<br>- a 419 middleware wraps `PreventRequestForgery` and, for `X-Inertia` requests, returns 303 back with a "page expired" toast (`LR/docs/inertia.md:852-890`);<br>- `Panel::middleware` and `Panel::auth_middleware`;<br>- user menu items (`MenuItem` with a url, icon and visibility ability) and `user_avatar`/`user_name` closures that feed `PanelUser`;<br>- **server-side theme (D30):** the user menu's Light/Dark/System choice is stored in an `appearance` cookie. Halogen's own middleware, never `web()`, reads it and renders `<html class="dark" style="color-scheme:dark">` in `app.html`, following `.claude/references/react-starter-kit/app/Http/Middleware/HandleAppearance.php:19`. A small cookie-backed hook replaces next-themes, which removes its inline script and any need for a CSP nonce on it. | `crates/halogen/src/routes.rs`, `crates/halogen/src/http/middleware/page_expired.rs` (new), `crates/halogen/src/http/middleware/handle_appearance.rs` (new), `crates/halogen/src/http/handlers/resources.rs` (`respond`), `crates/halogen/resources/views/app.html`, `packages/react/src/components/nav-user.tsx`, `packages/react/src/hooks/use-unsaved-changes.ts` (new), `packages/react/src/hooks/use-appearance.ts` (new), `packages/react/package.json` (remove next-themes) | todo |

**Acceptance**
- Demo resources appear under two groups, ordered by sort. A badge loads deferred without blocking navigation.
- The primary color override is visible.
- Navigating away from a dirty form prompts.
- An expired CSRF token on save keeps the form and shows the toast (E2E).
- With the `appearance` cookie set to dark, the first paint is dark with no flash, and the page has no inline theme script (E2E).

**Design notes**
- **Badges travel apart from the sidebar.** `panel.navigation` renders at once, so a badge can't sit in it. The badges of every resource with a `navigation_badge` arrive as one deferred shared prop, `navigationBadges`, in a `navigation` group of its own so that slow badge queries never hold back the page's deferred props, keyed by the item's URL (`schema::NavigationBadge { label, color }`, with the typed `Color` rather than R2's reserved `badge`/`badgeColor` strings, which it replaces). Between visits the sidebar keeps the last badges it loaded, so they don't blink. A panel without badges sends no prop and makes no extra request.
- **`navigation_badge` returns `laravel::Result<Option<Badge>>`,** sync or `async`: a count is a query, and an `Option` alone would make the resource swallow its error.
- **The server orders the sidebar:** the ungrouped items first, then the groups in `navigation_groups` order, then any other group in the order of its first item. In a group, the items with a `navigation_sort` lead, lowest first, then the rest in the panel's order. Filament sorts the unsorted ones alphabetically; keeping the declaration order lets the panel decide.
- **Groups are opt-in collapsible** (`NavigationGroup::collapsible()`), where Filament's are collapsible unless `collapsible(false)`: the R2 schema's `collapsible` defaults to `false`.
- A `NavigationItem` outside the panel's path renders as a plain link, not a prefetched Inertia one. A custom item is active on its exact URL, since a URL such as `/` would otherwise prefix every page.
