---
title: Integrate custom fields, columns and entries
description: Draw a field, column or entry with your own component, typed in Rust and registered in an asset module.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/themes
  - pages/custom-pages
  - testing/extensions
prerequisites:
  - concepts/schema-and-renderers
filament: Custom fields
---

Bind a stock stepper and stock displays to Shop's typed product columns. Read [schema and renderer boundaries](../concepts/schema-and-renderers.md) first; the browser implementation belongs to [Draw custom components](../../shared/custom-components.md).

## Generate the component

```shell
laravel make:halogen-component StockStepper
```

The command writes a Rust declaration, renderer component, props schema and asset-module registration. `--column` and `--entry` select read-only displays. The first renderer component also supplies the extension build configuration and scripts.

Follow the generated installation instructions before building. The selected panel renderer supplies frontend stubs.

## Type the props

Associate the registry name with serializable props:

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` control receives besides its field's props.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    /// How many units one press of a button adds or takes away.
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
}
# fn main() {}
```

`CustomField::Props` describes application-specific configuration, separate from standard field data. Serialize wire names as camelCase. Keep `resources/js/halogen/stock-stepper.schema.json` aligned with the struct and generate its `.schema.d.ts` from that schema. The frontend must not infer its wire type from handwritten duplicate declarations.

## Bind the field to a column

Use the declaration in the resource form:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockStepperProps {
#         pub step: i32,
#     }
#     pub struct StockStepper;
#     impl halogen::custom::CustomField for StockStepper {
#         const COMPONENT: &'static str = "StockStepper";
#         type Props = StockStepperProps;
#     }
# }
use halogen::custom::CustomField;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::components::{StockStepper, StockStepperProps};
use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            StockStepper::new(Product::stock, StockStepperProps { step: 10 })
                .label("Stock")
                .required(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Import `CustomField` for its constructor. `Product::stock` supplies the typed write target; ordinary validation, field authorization and input decoding still apply. Custom fields support the family's [shared options](../forms/field-basics.md).

A custom control doesn't need a separate write endpoint. Its browser sends edits through the field integration described in Shared, and resource saving follows the existing form path.

## Register the asset module

Declare the module and its component manifest on every consuming panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{AssetModule, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .asset_module(
            AssetModule::new::<React>("/build/halogen-extensions.js")
                .components(["StockStepper", "StockLevel", "StockLevelEntry"]),
        )
}
# fn main() {}
```

The renderer target must match the module's implementation. Its registry calls must use the same names as the Rust constants and manifest. Boot checks declarations rather than running JavaScript. A manifest entry doesn't prove that its loader resolves successfully.

Build with `npm run build:halogen` and deploy the entry and every emitted chunk together. The shared [asset-module contract](../../shared/asset-module-contract.md) explains loaders and import-map externals.

## Add a column

A custom column supplies typed display props and record-dependent props:

```rust,standalone_crate {title="src/admin/components/stock_level.rs"}
use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the stock's bar receives, in a cell and in an entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockLevelProps {
    /// Below this many units, the bar shows the warning color.
    pub reorder_at: i32,
    /// The number of units that fills the bar.
    pub full_at: i32,
}

/// The shop reorders below 10 units, and a full shelf holds 100.
pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };

pub struct StockLevel;

impl CustomColumn for StockLevel {
    const COMPONENT: &'static str = "StockLevel";
    type Props = StockLevelProps;
}

pub struct StockLevelEntry;

impl CustomEntry for StockLevelEntry {
    const COMPONENT: &'static str = "StockLevelEntry";
    type Props = StockLevelProps;
}
# fn main() {}
```

Bind it in the table:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockLevelProps {
#         pub reorder_at: i32,
#         pub full_at: i32,
#     }
#     pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };
#     pub struct StockLevel;
#     impl halogen::custom::CustomColumn for StockLevel {
#         const COMPONENT: &'static str = "StockLevel";
#         type Props = StockLevelProps;
#     }
# }
use halogen::custom::CustomColumn;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::components::{LEVELS, StockLevel};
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
        table.columns((
            TextColumn::new(Product::name).searchable(),
            StockLevel::new(Product::stock, LEVELS)
                .label("Stock")
                .sortable(),
        ))
    }
}
# fn main() {}
```

Its browser component receives projected record values and the custom props. Compute only data this user may read; props are sent to the browser even when the control doesn't print every property.

## Add an entry

Use a custom entry for the same information on a View page:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct StockLevelProps {
#         pub reorder_at: i32,
#         pub full_at: i32,
#     }
#     pub const LEVELS: StockLevelProps = StockLevelProps { reorder_at: 10, full_at: 100 };
#     pub struct StockLevelEntry;
#     impl halogen::custom::CustomEntry for StockLevelEntry {
#         const COMPONENT: &'static str = "StockLevelEntry";
#         type Props = StockLevelProps;
#     }
# }
use halogen::custom::CustomEntry;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::components::{LEVELS, StockLevelEntry};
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
        table.columns((TextColumn::new(Product::name).searchable(),))
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            TextEntry::new(Product::name),
            StockLevelEntry::new(Product::stock, LEVELS).label("Stock"),
        ))
    }
}
# fn main() {}
```

Import `CustomEntry` at its use site. Keep column and entry registry names distinct when their drawing differs. Manifest both names in the same module when it implements both.

## Check props and registration

Use `assert_custom_props` to validate representative serialized props against the committed `.schema.json`. Check the configured panel's boot as well. [Test server extensions](../testing/extensions.md) covers those helpers; Shared's [frontend conformance](../../shared/frontend-conformance.md) covers the browser behavior.

## See also

- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Asset modules](asset-modules.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
