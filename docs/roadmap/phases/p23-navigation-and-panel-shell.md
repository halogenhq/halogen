# P23: Navigation, branding and panel shell

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M2
- **Depends on:** R2, R4
- **Priority:** must-v1 for groups; should-v1 for the rest

| Task | Scope | Owns | Status |
|---|---|---|---|
| T23.1 | Navigation:<br>- `navigation_group = "Shop"` and `navigation_sort = 2` macro args;<br>- `Panel::navigation_groups([NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible()])`;<br>- an optional async `navigation_badge(user) -> Option<Badge>` sent as `inertia::defer`;<br>- `Panel::navigation_item(NavigationItem::new(..).url(..).group(..).visible(ability))`;<br>- `#[halogen::resource(navigation = false)]`.<br>Source: `F5/docs/06-navigation/01-overview.md:83-476`. | `crates/halogen/src/navigation.rs` (new), `crates/halogen-macros/src/args.rs`, `packages/react/src/components/nav-main.tsx` | todo |
| T23.2 | Branding:<br>- `brand_logo`, `dark_brand_logo`, `brand_logo_height`, `favicon`;<br>- `Panel::colors(Colors::new().primary(..))` emitted as a `<style>` overriding shadcn tokens under `:root` and `.dark` (`UI/apps/v4/content/docs/(root)/theming.mdx:39-92`);<br>- `Panel::theme_stylesheet(url)`. | `crates/halogen/src/panel.rs` (branding), `crates/halogen/resources/views/app.html`, `packages/react/src/components/app-sidebar.tsx`, `packages/react/src/layouts/auth-layout.tsx` | todo |
| T23.3 | Shell behaviour:<br>- `Panel::unsaved_changes_alerts()` (Inertia `before` event plus `beforeunload`, from the R4 `isDirty`);<br>- non-GET 404 and 5xx become an error toast plus `Redirect::back()` instead of replacing the page;<br>- a 419 middleware wraps `PreventRequestForgery` and, for `X-Inertia` requests, returns 303 back with a "page expired" toast (`LR/docs/inertia.md:852-890`);<br>- `Panel::middleware` and `Panel::auth_middleware`;<br>- user menu items (`MenuItem` with a url, icon and visibility ability) and `user_avatar`/`user_name` closures that feed `PanelUser`. | `crates/halogen/src/routes.rs`, `crates/halogen/src/http/middleware/page_expired.rs` (new), `crates/halogen/src/http/handlers/resources.rs` (`respond`), `packages/react/src/components/nav-user.tsx`, `packages/react/src/hooks/use-unsaved-changes.ts` (new) | todo |

**Acceptance**
- Demo resources appear under two groups, ordered by sort. A badge loads deferred without blocking navigation.
- The primary color override is visible.
- Navigating away from a dirty form prompts.
- An expired CSRF token on save keeps the form and shows the toast (E2E).
