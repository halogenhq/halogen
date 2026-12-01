---
name: halogen-frontend
description: Works on Halogen's React renderer in packages/react — Inertia v3 pages and forms, shadcn/ui on Base UI, TanStack Table v9 server-driven tables, theming, the build into crates/halogen/dist and the dev loop. Use when editing anything under packages/react or crates/halogen/dist.
---

# Halogen Frontend (packages/react)

> Vendored skill `inertia-frontend` covers general Inertia v3 + React conventions; this skill covers what is specific to Halogen.

## Stack and versions

React 19, `@inertiajs/react` 3.x, Vite 8 (stock, not vite-plus), Tailwind 4, shadcn CLI `4.23.1` with the `base-nova` style on Base UI, `@tanstack/react-table` **exactly** `9.3.1`, lucide icons, sonner, next-themes. Node 24 (`.node-version`).

- Don't add `@tanstack/react-store`/`@tanstack/store` directly. A second copy silently breaks table updates (TanStack issue #6677).
- Don't enable the React Compiler. Several v9 issues are open against it.

## Layout and naming

```
src/app.tsx                 createInertiaApp + ThemeProvider + TooltipProvider + Toaster
src/pages/**                PascalCase, matching inertia::render("Halogen/<Path>")
src/layouts/                app-layout.tsx, auth-layout.tsx
src/components/             kebab-case (app-sidebar.tsx, data-table.tsx, …); ui/ = shadcn (do not hand-edit beyond small fixes)
src/hooks/                  use-*.ts
src/types/                  index.ts (+ schema.gen.ts from halogen-schema), inertia.d.ts augments InertiaConfig
```

- Shared props come from `usePage().props` and are typed through `InertiaConfig.sharedPageProps` (`panel`, `auth`). Flash data is typed through `flashDataType` (`toast`).
- Prefer Inertia's `<Form action method transform resetOnError>` for forms. Use `router.get(url, params, { preserveState: true, preserveScroll: true, replace: true })` for table state.
- Page titles are `<Head title={\`${title} · ${panel.brand}\`} />`. The server's head template matches.

## TanStack Table v9 (server-driven)

- Register features once at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, ... })`.
- Build columns with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`. A plain array that mixes display and accessor columns does not type-check.
- Use `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })`. State comes from server props. `on*Change` handlers call `functionalUpdate` and make an Inertia visit.
- Render with `<table.FlexRender header|cell />`. Rows, columns and cells use prototype methods, so never destructure them (`const { getValue } = row` breaks).
- For selection across pages use `getSelectedRowIds()`. "Select all matching" needs its own flag.

## shadcn on Base UI

- Compose with `render={<Link … />}`, not `asChild`.
- Use `Select` with an `items` prop so `SelectValue` shows labels.
- `DropdownMenuItem` has `variant="destructive"`.
- `AlertDialogAction` takes `variant`.
- Theme with the CSS variables in `src/css/app.css` (light and `.dark`). Never hard-code colors.

## Build and dev loop

- `npm run types:check && npm run build` writes `crates/halogen/dist/` (stable `app.js`/`app.css` plus fonts in `assets/`). **Commit `dist`**: CI rebuilds it and fails on any diff.
- Dev: point the demo at the workspace crate, set `APP_DEBUG=true`, and run `npm run watch`. `embed!` reads `dist` from disk in debug builds, so you only reload the browser.
- The bundle budget is under 150 KB gzip for the initial load once P4/T4.5 code splitting lands. Check `npm run build` output before adding heavy dependencies.
