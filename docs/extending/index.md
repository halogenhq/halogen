---
title: Extending Halogen
description: Which extension point fits which need, from a component of your own to a render hook, a theme, a plugin, a record store or a renderer.
type: concept
related:
  - extending/custom-components
  - extending/build-a-plugin
  - extending/renderers
  - panels/custom-pages
prerequisites:
  - core-concepts/frontend
---

Halogen's renderer draws every field, column, entry, widget and page that Halogen offers, so a panel built from them alone needs no frontend code. When the shop needs something Halogen doesn't draw, or wants to package what it built for another application, it extends Halogen at one of a few fixed points, each typed in Rust and checked when the panel boots.

## Pick the extension point

| You want | Use |
|---|---|
| A form control, a table cell or an entry that Halogen doesn't draw, such as a stock stepper | [A custom field, column or entry](custom-components.md) |
| A component that runs whatever renderer draws the panel, or that ships in a plugin | [A custom element](custom-elements.md) |
| Content in the layout around the pages, such as a note under the login form | [A render hook](render-hooks.md) |
| A whole page drawn by your own component | [A custom page](../panels/custom-pages.md) |
| Your components' styles, or the panel's tokens changed | [A custom theme](themes.md) and the [CSS hooks](css-hooks.md) |
| Resources, pages, hooks and modules gathered under one ID, for one panel or for any application | [A plugin](build-a-plugin.md) |
| Records that come from somewhere other than the database | [A record store](../resources/record-stores.md) |
| The panel drawn by another UI framework | [A renderer](write-a-renderer.md) |
| Different code from the generators | [The generators' templates](generators.md) |

## Two halves, one type

Every component of yours has two halves. A Rust type names it and types its props with a struct that ts-rs exports to TypeScript. The component itself lives in an [asset module](asset-modules.md), an ES module that registers it under that name:

```rust,standalone_crate {title="src/admin/components/login_help.rs"}
use halogen::HookComponent;
use serde::Serialize;

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/login-help.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct LoginHelpProps {
    pub contact: String,
}

pub struct LoginHelp;

impl HookComponent for LoginHelp {
    const COMPONENT: &'static str = "LoginHelp";
    type Props = LoginHelpProps;
}
# fn main() {}
```

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('LoginHelp', 'app-login-help', () => import('./components/login-help.js'));
```

Both halves read the same struct, so renaming a prop in Rust breaks the component's type check rather than a page in production.

## The module decides the kind

Nothing in the Rust half names a UI framework. The module that registers a component decides what it is: one of the renderer's own components, written in its framework, or a standard custom element, written with any framework or none. A component switches between the two with no change in Rust. A plugin whose components are custom elements runs on every renderer.

## The boot checks the seams

The panel checks every extension when it boots, before the first request: a component that no module lists, a plugin built for another schema version, two plugins with one ID, a slug that two resources share, a module written for another renderer. Each problem names what's wrong and how to fix it, and the panel reports them all at once. A plugin passes the same checks in a test with `assert_plugin_conforms`.

## Guides

- [Write a custom field, column or entry](custom-components.md)
- [Write a component for every renderer](custom-elements.md)
- [Insert content with render hooks](render-hooks.md)
- [Write a custom theme](themes.md)
- [Build a plugin](build-a-plugin.md)
- [Publish a plugin](publish-a-plugin.md)
- [Write a renderer](write-a-renderer.md)
- [Customize the generators](generators.md)

## Concepts

- [Renderers](renderers.md)

## Reference

- [The custom element contract](element-contract.md)
- [Render hook places](render-hook-places.md)
- [Asset modules](asset-modules.md)
- [CSS hooks](css-hooks.md)
- [`Plugin`](plugin-reference.md)
- [The renderer contract](renderer-contract.md)
