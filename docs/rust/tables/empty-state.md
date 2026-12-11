---
title: Design the empty state
description: Customize empty-list wording, offer a header action or replace the empty state with an application component.
type: how-to
related:
  - resources/list-page
  - actions/placing-actions
  - extending/render-hooks
  - resources/imports
prerequisites:
  - tables
filament: emptyState
---

Give an empty catalog a useful explanation and an authorized action that can populate it.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## What every empty list shows

An unfiltered list with no rows shows **No products**, using the resource’s label, and **New product** when creation is allowed. Searches and filters with no matches show **No products match** and **Reset**. An empty tab uses the ordinary empty state. No empty state displays a pager.

## Word it for your list

Set `empty_state_heading`, `empty_state_description` and `empty_state_icon` in the resource’s table. Application wording can use catalog labels. These settings apply to ordinary emptiness; the no-match state retains its translated recovery wording.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An empty product list under its Name header, with a package icon, No products in the catalog and Products show here once an admin adds them."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::Icon;

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .empty_state_heading("No products in the catalog")
            .empty_state_description("Products show here once an admin adds them.")
            .empty_state_icon(Icon::PackageOpen)
    }
}
# fn main() {}
```

## Offer the action that fills the list

Call `empty_state_action::<A>()` with a list-header action type, and declare that action in `index_header_actions`. Missing registration fails boot. The action’s authorization still runs; a read-only table suppresses its trigger.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .empty_state_action::<SyncSupplierCatalog>()
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<SyncSupplierCatalog>()
    }
}

/// Pulls the supplier's catalog into the shop's products, as drafts.
#[derive(Action)]
pub struct SyncSupplierCatalog;

impl ResourceAction<ProductResource> for SyncSupplierCatalog {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Sync supplier catalog").icon(Icon::RefreshCw)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(ProductPolicy::create(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let synced = supplier::sync_catalog().await?;
        Ok(ActionResult::success(format!("{synced} products synced as drafts.")))
    }
}
# mod supplier {
#     pub async fn sync_catalog() -> laravel::Result<usize> { Ok(0) }
# }
# fn main() {}
```

## Draw it with your own component

Define a typed render-hook component and pass its props to `empty_state::<C>`. Its matching frontend registration belongs in the asset module. [Insert content with render hooks](../extending/render-hooks.md) explains that contract.

```rust,standalone_crate {title="src/admin/components/catalog_empty.rs"}
# use app::*;
use halogen::HookComponent;
use serde::Serialize;

/// What `CatalogEmpty` receives as `props`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEmptyProps {
    /// Where the guide to setting up the catalog lives.
    pub guide_url: String,
}

pub struct CatalogEmpty;

impl HookComponent for CatalogEmpty {
    const COMPONENT: &'static str = "CatalogEmpty";
    type Props = CatalogEmptyProps;
}
# fn main() {}
```

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# use serde::Serialize;
# #[derive(Serialize)]
# pub struct CatalogEmptyProps { pub guide_url: String }
# pub struct CatalogEmpty;
# impl halogen::HookComponent for CatalogEmpty {
#     const COMPONENT: &'static str = "CatalogEmpty";
#     type Props = CatalogEmptyProps;
# }
# fn table(table: Table<Product>) -> Table<Product> {
table.empty_state::<CatalogEmpty>(CatalogEmptyProps {
    guide_url: "https://help.example.com/catalog".into(),
})
# }
# fn main() {}
```

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

## See also

- How-to: [Customize the List page](../resources/list-page.md)
- How-to: [Import records](../resources/imports.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
