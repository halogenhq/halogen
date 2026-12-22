---
title: Render Hooks
description: Insert a component at a named place and choose which users, pages and records supply its props.
type: reference
api:
  rust: halogen::RenderHook
  go: halogenhq.dev/halogen.RenderHook
related:
  - extending/custom-components
  - extending/custom-elements
  - extending/asset-modules
---

A render hook places a component beside existing content, such as a help link below the login form.

::include[../../rust/examples/shop/src/admin/components/login_help.rs#extending/render-hooks/1]{meta='title="src/admin/components/login_help.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/admin/login_help.go#extending/render-hooks/1]{meta='title="admin/login_help.go"'}

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/admin/panel.go#extending/render-hooks/2]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Registration | `render_hook`, `render_hook_with` | `RenderHooks`, `NewRenderHook` | Pairs a place with a component. |
| Data | `props`, `props_with` | `Props`, `PropsFunc` | Supplies fixed data or computes it for the signed-in user and page. |
| Access | `visible_for` | `VisibleFor` | Checks an ability before sending the hook or computing props. |
| Resources | `resource` | `Resources` | Limits the hook to registered resources. |
| Pages | `pages` | `Pages` | Limits where the renderer displays it. |

## Places [#places]

Use :rust[`RenderHook::LoginFormAfter`]:go[`schema.RenderHookLoginFormAfter`] for `loginFormAfter`. The same naming rule applies throughout.

| Place | Position |
|---|---|
| `headEnd`, `bodyEnd` | End of the document head or body |
| `loginFormBefore`, `loginFormAfter` | Around sign-in |
| `requestPasswordResetFormBefore`, `requestPasswordResetFormAfter` | Around the reset request |
| `resetPasswordFormBefore`, `resetPasswordFormAfter` | Around password replacement |
| `sidebarNavStart`, `sidebarNavEnd` | Inside sidebar navigation |
| `userMenuBefore`, `userMenuAfter`, `tenantMenuBefore`, `tenantMenuAfter` | Outside each menu |
| `userMenuItemsBefore`, `userMenuItemsAfter`, `tenantMenuItemsBefore`, `tenantMenuItemsAfter` | Inside each menu |
| `topbarStart`, `topbarEnd`, `globalSearchBefore`, `globalSearchAfter` | Ends of the top bar or beside search |
| `contentBefore`, `contentAfter`, `subNavigationBefore`, `subNavigationAfter` | Around page content or sub-navigation |
| `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter`, `pageHeaderActionsBefore`, `pageHeaderActionsAfter` | Around the heading or header actions |
| `pageHeaderWidgetsBefore`, `pageHeaderWidgetsAfter`, `pageFooterWidgetsBefore`, `pageFooterWidgetsAfter` | Around each group of widgets |
| `listRecordsTabsStart`, `listRecordsTabsEnd`, `listRecordsTableBefore`, `listRecordsTableAfter` | Inside list tabs or around the table |
| `relationManagerBefore`, `relationManagerAfter` | Around relation managers |
| `tableToolbarStart`, `tableToolbarEnd`, `tableEmptyStateEnd` | Toolbar ends or below the empty state |
| `tableRecordActionsBefore`, `tableRecordActionsAfter` | Beside each row's actions, with its `recordKey` |
| `formStart`, `formEnd` | Around the fields |
| `actionModalContentBefore`, `actionModalContentAfter` | Around the modal body |
| `tableWidgetStart`, `tableWidgetEnd` | Inside a table widget |

Guests receive hooks only at document, login and password reset places. Those hooks must use fixed props without an ability. Keep private data out of fixed props.

:rust[A `HookComponent` declares `COMPONENT` and its serializable `Props`.]:go[A hook needs a component name and either `Props` or `PropsFunc`.] The [asset module](asset-modules.md) must list that name. The component reads `RenderHookProps.props`.

## Limit a notice to product forms

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/pages/panel.go#extending/render-hooks/3]{meta='title="admin/panel.go"'}

Page selection controls display. A callback can run on other pages of the resource. Check access before loading private data.

## Count orders for authorized users

The renderer requests `renderHookProps` when the hook enters view. It uses `propsKey` to find the result. Several registrations at the same place render in order.

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/user/panel.go#extending/render-hooks/4]{meta='title="admin/panel.go"'}

## Read the current record

Read the resource slug through :rust[`HookPage::resource_slug`]:go[`HookPage.Resource`]. Use :rust[`record_key`]:go[`RecordKey`] on View and Edit. Handle a missing key when the page has no record.

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/record/panel.go#extending/render-hooks/5]{meta='title="admin/panel.go"'}
