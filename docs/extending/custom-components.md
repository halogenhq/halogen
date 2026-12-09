---
title: Write a custom field, column or entry
description: Give a form field, a table cell or an entry a component of your own, typed by a Rust struct and registered in an asset module.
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

Draw a form field, a table cell or an entry with a component of your own, while the server keeps validating, authorizing and writing the value as it does for a built-in field.

Before you start: the panel draws every built-in component with its [renderer](renderers.md), and your component reaches it through an [asset module](asset-modules.md). [Renderers and the frontend](../core-concepts/frontend.md) explains how the two fit.

A custom component has two halves, in the order you write them:

1. A Rust type that names the component and types what it receives, as a struct that ts-rs exports to TypeScript.
2. The component itself, in an asset module that registers it under that name.

Both halves read the same struct. Rename a prop in Rust, and the component's type check fails before a page does.

## Generate the component

The shop's staff restock in cartons of ten, so its product form gets a stepper for the stock: one press adds or takes away a carton, and the number stays editable.

```shell
laravel make:halogen-component StockStepper
```

The command writes three things for the panel's renderer:

- `src/admin/components/stock_stepper.rs`: the `StockStepper` type and its `StockStepperProps`;
- `resources/js/halogen/components/stock-stepper.tsx`: the React component;
- the line that registers it in `resources/js/halogen-extensions.ts`, the application's asset module.

When the application has no asset module yet, the command also writes what builds and loads one: `vite.halogen.config.ts`, the `build:halogen` and `watch:halogen` scripts in `package.json`, and the `asset_module` line in the panel. It then prints the `npm install` line for the renderer's package and Vite. `--column` and `--entry` write a column or an entry instead of a field. [Customize the generators](generators.md) covers the templates behind these files.

## Type the props in Rust

The field's type implements `CustomField`, which names the component that the module registers and the struct of props that it receives:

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

`cargo test` runs the export that `#[ts(export)]` adds, and writes `resources/js/halogen/stock-stepper.gen.ts` beside the component. Commit that file with the component, since the component's type check reads it.

The field goes in the resource's form like any other, built with `new` from a typed column and the props:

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

`StockStepper::new` needs `CustomField` in scope. The field takes every [field option](../forms/field-basics.md), such as `label`, `required`, `helper_text`, conditions and visibility, because your component supplies only the control. The server still validates the field against its rules, evaluates its conditions, and decodes the value into the column's type, `i32` here, before it writes it.

**Binds to:** any column whose type a form writes, as for a built-in field.

## Write the control

The component receives the field's schema as `component`, with your props in `component.props`, and the field's `value`. It writes the value back with `onChange`. `@halogenhq/core` types all of it as `CustomFieldProps<StockStepperProps>`:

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
                onChange={(event) => onChange(event.target.valueAsNumber)}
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

The panel draws the label, the helper text and the error around the control. It passes what makes the control a labelled one:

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

The value is typed only as far as the column allows. A JSON column holds whatever the control writes, so a control over one checks what it reads.

The component builds with the panel's primitives from `@halogenhq/react`, here `InputGroup` and `Icon`, so it matches the panel in light and dark mode, in its accent and in its density. [Write a custom theme](themes.md#use-the-panels-primitives) lists them.

## Register it in the asset module

The generator added one line to `resources/js/halogen-extensions.ts`:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
```

The name is the `COMPONENT` of the Rust type. The loader imports the component's file, so it downloads the first time a page shows the field, and the module that the panel loads up front holds little besides these calls.

The panel loads the module and lists what it registers, which its boot checks:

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

`AssetModule::new::<React>` says the module's components are React components, written for the panel's renderer. A component that the panel renders and no module lists fails the boot, naming the resource and the component. The generator adds each name it registers to `components([..])`; [Asset modules](asset-modules.md#manifests) has the details.

## Build the module

```shell
npm run build:halogen
```

Vite's library mode builds `resources/js/halogen-extensions.ts` into `public/build/halogen-extensions.js`, and each component into a chunk of its own under `public/build/halogen/`. The configuration leaves external every module that the page's import map provides, such as `react`, `@halogenhq/core` and `@halogenhq/react`, so your components run on the panel's one copy of each. `npm run watch:halogen` rebuilds on each change.

Commit what the build writes if your server runs without Node. The panel loads the module at its content hash, so a deploy that changes it reloads the pages that browsers hold open.

## Add a column

A table cell takes a component through `CustomColumn`. The shop's product list shows each product's stock as a bar that turns to the warning color below the reorder level:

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

The column goes in the resource's `table`:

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

A custom column takes the shared [column options](../tables/column-basics.md) and `sortable`. Its cell receives the column's schema as `column`, with your props in `column.props`, the cell's `value` and the row's `record`, typed as `CustomColumnProps`:

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps, CustomEntryProps } from '@halogenhq/core';
import type { StockLevelProps } from '../stock-level.gen';

function Bar({ units, reorderAt, fullAt }: { units: number } & StockLevelProps) {
    const width = Math.min(100, Math.round((units / fullAt) * 100));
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

## Add an entry

An entry of a View page takes a component through `CustomEntry`, as the second type above does. Its component receives the entry's schema as `component`, with your props in `component.props`, and the record's `value`, typed as `CustomEntryProps`. The panel draws the entry's label around it.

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

Both components live in one file, so the module registers each from the same import:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

const stockLevel = () => import('./halogen/components/stock-level');

registerHalogenComponent('StockStepper', () => import('./halogen/components/stock-stepper'));
registerHalogenComponent('StockLevel', () => stockLevel().then((module) => ({ default: module.StockLevel })));
registerHalogenComponent('StockLevelEntry', () =>
    stockLevel().then((module) => ({ default: module.StockLevelEntry })),
);
```

A widget takes a component of its own in the same way, through `CustomWidget`: [Write a widget](../dashboards-and-widgets/write-a-widget.md) shows it.

## Style the component

The renderer's stylesheet holds the utilities of its own components and no others. Classes that only your components use, such as `w-20` above, need a [custom theme](themes.md), which compiles your components' utilities with the panel's in one pass. The theme that `make:halogen-theme` writes reads `resources/js/halogen` already.

## Troubleshooting

### The panel fails to boot: none of the panel's asset modules lists it

```text
the panel at `/admin` can't boot:
- ProductResource renders the component `StockStepper`, which none of the panel's asset modules lists: register it in one, and list it, as in `AssetModule::new::<R>(url).components(["StockStepper"])`
```

The resource renders the component, and the module's `components([..])` leaves it out. Add the name to the module that registers it.

### The field shows "No asset module registers StockStepper"

The page loaded the panel's modules, and none of them called `registerHalogenComponent('StockStepper', ..)`. Check that the name in the module matches the Rust type's `COMPONENT`, and that `npm run build:halogen` ran after you added the line. When the module itself failed to load, the notice names it: "StockStepper can't show, since the asset module /build/halogen-extensions.js failed to load." The rest of the page keeps working in both cases.

### The component's classes have no effect

The renderer's stylesheet doesn't hold them. Build a [custom theme](themes.md) that names your components' directory as a source.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Write a component for every renderer](custom-elements.md)
- How-to: [Build a page with your own components](../panels/custom-pages.md)
- Testing: [Test plugins, stores and renderers](../testing/extensions.md)
