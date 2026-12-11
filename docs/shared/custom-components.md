---
title: "Draw custom fields, columns, entries and hook content"
description: Draw typed application fields, columns, entries, widgets and hook content, then register and load them in the panel.
type: how-to
related:
  - shared/javascript-core
  - shared/asset-module-contract
  - shared/accessibility
prerequisites:
  - shared/schema
---

A custom component draws application-specific content while the panel keeps the surrounding field, table or layout behavior.

Start with the [edition component guide](../rust/extending/custom-components.md): declare its server props, generate its `.schema.json` and `.schema.d.ts`, bind it to the form or table and list its registry name in an asset module. This guide implements the browser half for React.

## Draw the control

A stock field can use the panel's `Input` primitive. Its generated `StockStepperProps` supplies `step`. The panel supplies the outer label, helper text and error.

```tsx {title="resources/js/halogen/components/stock-stepper.tsx"}
import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/react';
import type { StockStepperProps } from '../stock-stepper.schema';

export default function StockStepper({
    component, value, onChange, onBlur, id,
    ariaDescribedBy, error, disabled,
}: CustomFieldProps<StockStepperProps>) {
    return (
        <Input
            id={id}
            type="number"
            step={component.props.step}
            value={typeof value === 'number' ? value : ''}
            disabled={disabled}
            aria-describedby={ariaDescribedBy}
            aria-invalid={Boolean(error)}
            onBlur={onBlur}
            onChange={(event) => {
                const number = event.currentTarget.valueAsNumber;
                onChange(Number.isNaN(number) ? null : number);
            }}
        />
    );
}
```

Forward `onBlur` so live-on-blur fields can make their round trip. Use `onChange` to write the form state; a local component state alone won't submit. An empty number input emits null rather than a non-JSON numeric value.

The server's declared type and validation still decide whether a submitted value is valid. A custom control doesn't grant write access to hidden or disabled fields.

## Register the loader

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('StockStepper',
    () => import('./halogen/components/stock-stepper'));
```

The registry name must exactly match the server declaration and its asset-module manifest. The loader returns a module with a default export. Don't register under a built-in component name or reuse another component, page or element's name.

## Draw a column or entry

A column receives the record as well as its cell value. Keep formatting local and avoid fetching a hidden record attribute.

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';

export default function StockLevel({ value }: CustomColumnProps) {
    return <span className="tabular-nums">{String(value ?? '')}</span>;
}
```

An entry uses `CustomEntryProps<P>` and reads `component.props` and `value`. The panel supplies its label. A widget uses `CustomWidgetProps<P>` with data under `data`; a hook component uses `RenderHookProps<P>` with data under `props`.

Choose a custom element when the same browser implementation must work across renderers. [Build a custom element](custom-elements.md) uses the shared lifecycle instead of React props.

## Build and load the module

Use the generated Vite configuration, whose external imports match the panel import map:

```shell
npm run build:halogen
```

Deploy its entry, chunks and any stylesheets together. The panel loads the entry before page resolution, then loads the component chunk on first use. Keep application utility classes within the theme's source scan; an asset-module build doesn't make those classes appear in the main stylesheet.

## Verify the component

Check label activation, typing, clearing, blur, disabled state and a server validation error. Check that focus and caret survive updates. Test a field inside a narrow modal as well as on a full page. A column or entry needs empty and null values as well as a populated record.

A missing entry, missing registration and failed component chunk have different notices. Use the [asset-module failure reference](asset-module-contract.md#failure-behavior) to identify which boundary failed.

## See also

- Reference: [Component props](javascript-core.md#contract-and-component-types)
- Reference: [React primitives](javascript-react.md)
- Reference: [Asset modules](asset-module-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
