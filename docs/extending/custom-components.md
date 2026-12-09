---
title: Write a custom field, column or entry
description: Draw a field, column or entry with your own component, typed in Rust and registered in an asset module.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/themes
  - panels/custom-pages
  - testing/extensions
prerequisites:
  - core-concepts/frontend
filament: Custom fields
---

Give Shop's product form a stock stepper, then reuse a stock display in its table and View page.

Before you start: read [Renderers and the frontend](../core-concepts/frontend.md) and [Asset modules](asset-modules.md). This guide writes React components for a [panel drawn by `halogen_react::React`](renderers.md).

## Generate the component

```shell
laravel make:halogen-component StockStepper
```

The command creates `src/admin/components/stock_stepper.rs` and `resources/js/halogen/components/stock-stepper.tsx`, then registers the component in `resources/js/halogen-extensions.ts`. Use `--column` or `--entry` to generate those kinds instead.

For the first renderer component, it also supplies `vite.halogen.config.ts`, the `build:halogen` and `watch:halogen` scripts, and the panel's asset-module registration. Follow the printed npm installation command before building. [Customize the generators](generators.md) describes the templates.

## Type the props in Rust

Declare the number of units each button adds or subtracts:

```rust,standalone_crate {title="src/admin/components/stock_stepper.rs"}
use halogen::custom::CustomField;
use serde::Serialize;

/// What the `StockStepper` control receives besides its field's props.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-stepper.gen.ts"
)]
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

`CustomField` associates `StockStepper` with its registry name and props. Run `cargo test` to export the TypeScript type through `#[ts(export)]`, and commit `resources/js/halogen/stock-stepper.gen.ts` with the component.

Use the field in the product resource's `form`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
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

Keep `CustomField` in scope for `StockStepper::new`. The typed column binds this control to `Product::stock`, an `i32`. The server evaluates conditions, validates input and decodes the column value before writing, through the ordinary form path.

Custom fields accept the shared [field options](../forms/field-basics.md), including labels, helper text, rules and visibility. They bind to column types supported by form writes.

## Write the control

The control reads its step from `component.props` and sends edits through `onChange`:

```tsx {title="resources/js/halogen/components/stock-stepper.tsx"}
import type { CustomFieldProps } from '@halogenhq/core';
import { Icon, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@halogenhq/react';
import type { StockStepperProps } from '../stock-stepper.gen';

/** The stock of a product, in units, with buttons that add or take away a carton. */
export default function StockStepper({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
}: CustomFieldProps<StockStepperProps>) {
    const { step } = component.props;
    const units = typeof value === 'number' ? value : Number(value ?? 0) || 0;

    return (
        <InputGroup>
            <InputGroupAddon>
                <InputGroupButton
                    aria-label={`Take away ${step}`}
                    disabled={disabled || units < step}
                    onClick={() => onChange(units - step)}
                >
                    <Icon name="minus" />
                </InputGroupButton>
            </InputGroupAddon>
            <InputGroupInput
                id={id}
                type="number"
                min={0}
                aria-describedby={ariaDescribedBy}
                aria-invalid={!!error}
                disabled={disabled}
                value={units}
                onBlur={onBlur}
                onChange={(event) => onChange(event.target.value)}
            />
            <InputGroupAddon align="inline-end">
                <InputGroupButton
                    aria-label={`Add ${step}`}
                    disabled={disabled}
                    onClick={() => onChange(units + step)}
                >
                    <Icon name="plus" />
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    );
}
```

| Prop | What it is |
|---|---|
| `component` | The field's schema, with your props as `component.props` |
| `value` | The field's current value in the form |
| `onChange(value)` | Writes the value, which the server decodes into the column's type |
| `onBlur()` | Marks the field touched, which a live field sends to the server |
| `id` | The id that the field's label points to: give it to the control |
| `ariaDescribedBy` | The ids of the helper text and the error: give them to the control |
| `error` | The field's validation message, if any |
| `disabled` | Whether the field is disabled |

`CustomFieldProps` comes from `@halogenhq/core`; the UI primitives come from `@halogenhq/react`. Give the input its supplied ID and descriptions so the surrounding label, helper text and error remain connected. Validate the shape of values you read from JSON columns.

## Register it in the asset module

Register the component's default export with a lazy loader:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
```

The name must match `StockStepper::COMPONENT`. The loader runs when the field first appears. On the panel, declare the module and the components it registers, including the stock displays added below:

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

The `React` target identifies the framework used by the module. Boot checks require each rendered component to appear in a compatible module's manifest; see [Manifests](asset-modules.md#manifests).

## Build the module

```shell
npm run build:halogen
```

Vite's library build writes `public/build/halogen-extensions.js` and component chunks under `public/build/halogen/`. The generated configuration keeps import-map specifiers external, so the components share the panel's registry, framework and Inertia router. Use `npm run watch:halogen` during development.

Deploy all output files together. Commit them when the server builds without Node. Their content versions contribute to Inertia's asset version.

## Add a column

Declare a stock display that changes tone below a reorder level. The same props also serve an entry:

```rust,standalone_crate {title="src/admin/components/stock_level.rs"}
use halogen::custom::{CustomColumn, CustomEntry};
use serde::Serialize;

/// What the stock's bar receives, in a cell and in an entry.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-level.gen.ts"
)]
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

Add the column to the product resource's `table`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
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

A custom column accepts the shared [column options](../tables/column-basics.md), including `sortable`. Its component receives `column`, `value` and `record` through `CustomColumnProps`.

Write the bar and both display components in one file:

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps, CustomEntryProps } from '@halogenhq/core';
import type { StockLevelProps } from '../stock-level.gen';

function Bar({ units, reorderAt, fullAt }: { units: number } & StockLevelProps) {
    const width = Math.max(0, Math.min(100, Math.round((units / fullAt) * 100)));
    const tone = units < reorderAt ? 'bg-warning' : 'bg-success';
    return (
        <div className="flex items-center gap-2">
            <div className="h-1.5 w-20 overflow-hidden rounded-full bg-muted" aria-hidden="true">
                <div className={`h-full ${tone}`} style={{ width: `${width}%` }} />
            </div>
            <span className="tabular-nums">{units}</span>
        </div>
    );
}

export function StockLevel({ column, value }: CustomColumnProps<StockLevelProps>) {
    return <Bar units={Number(value ?? 0)} {...column.props} />;
}

export function StockLevelEntry({ component, value }: CustomEntryProps<StockLevelProps>) {
    return <Bar units={Number(value ?? 0)} {...component.props} />;
}
```

The bar clamps its width between zero and 100 percent while showing the actual stock count as text.

## Add an entry

Use `StockLevelEntry` in the product resource's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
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

`CustomEntryProps` supplies `component` and `value`; the panel draws the label around the component. Register both named exports along with the stepper:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

const stockLevel = () => import('./halogen/components/stock-level');

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
registerHalogenComponent('StockLevel', () => stockLevel().then((module) => ({ default: module.StockLevel })));
registerHalogenComponent('StockLevelEntry', () =>
    stockLevel().then((module) => ({ default: module.StockLevelEntry })),
);
```

For a widget with its own component, use `CustomWidget`; [Write a widget](../dashboards-and-widgets/write-a-widget.md) covers its data and rendering.

## Style the component

Build a [custom theme](themes.md) to compile utilities used only by your components, such as `w-20`. The generated theme scans `resources/js/halogen`. The renderer's primitives provide the control styling; [Use the panel's primitives](themes.md#use-the-panels-primitives) lists them.

## Troubleshooting

### The panel fails to boot: none of the panel's asset modules lists it

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

Add `StockStepper` to the `components` manifest of the module that registers it.

### The field shows "No asset module registers StockStepper"

Check the registration name against `COMPONENT`, rebuild the module, and deploy its chunks. A notice naming a failed asset module indicates a loading error; inspect that request in the browser. Other components remain usable.

### The component's classes have no effect

Add its directory to the theme's sources and rebuild the theme.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- How-to: [Build a page with your own components](../panels/custom-pages.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
