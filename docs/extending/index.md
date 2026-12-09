---
title: Extending Halogen
description: Choose a component, custom element, render hook, theme, plugin, record store or renderer for the part of Halogen you want to extend.
type: concept
related:
  - extending/custom-components
  - extending/build-a-plugin
  - extending/renderers
  - panels/custom-pages
prerequisites:
  - core-concepts/frontend
---

Halogen offers extension points for controls, layout content, styles and reusable panel features. Choose the part you need to supply; the panel keeps responsibility for its routes, authorization and schema.

## Extension points

| Part of the panel | Extension |
|---|---|
| A form control, table cell or record value | A custom field, column or entry |
| A component shared across renderers | A custom element |
| Content around a page or in the navigation | A render hook |
| A page with your own content | A [custom page](../panels/custom-pages.md) |
| Utilities and design tokens | A theme |
| Features installed together | A plugin |
| Records outside the database | A [record store](../resources/record-stores.md) |
| The framework that draws the panel | A renderer |
| Code written by commands | Generator templates |

## Components and modules

A Rust type supplies a component name and a serializable props type. For example, a note below Shop's login form declares its contact address:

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

An asset module registers the implementation under that name:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('LoginHelp', 'app-login-help', () => import('./components/login-help.js'));
```

The implementation can be a component of the panel's renderer or a standard custom element. The Rust declaration works with either. Exported TypeScript props let your frontend check the data it receives.

The module's target determines which renderer can load it. Modules targeting `CustomElements` work with every renderer; modules targeting `React` contain React components. The panel checks the manifest of component names before serving requests. A plugin supplies its own manifests and declares the schema version its assets use.

## Guides

- [Write a custom field, column or entry](custom-components.md)
- [Write a component for every renderer](custom-elements.md)
- [Insert content with render hooks](render-hooks.md)
- [Write a custom theme](themes.md)
- [Build a plugin](build-a-plugin.md)
- [Publish a plugin](publish-a-plugin.md)
- [Write a renderer](write-a-renderer.md)
- [Customize the generators](generators.md)

## Reference

- [Renderers](renderers.md) explains the boundary between the schema and its drawing.
- [The custom element contract](element-contract.md)
- [Render hook places](render-hook-places.md)
- [Asset modules](asset-modules.md)
- [CSS hooks](css-hooks.md)
- [`Plugin`](plugin-reference.md)
- [The renderer contract](renderer-contract.md)
