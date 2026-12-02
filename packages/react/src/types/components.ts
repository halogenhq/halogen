import type { BuiltinComponent, Component } from './schema.gen';

/** A component that no built-in renders, such as a plugin's. Its props are untyped JSON. */
export type UnknownComponent = Component;

/**
 * Any component a form holds. Narrow it with `isBuiltin` first, then `switch` on `component`: a union
 * that keeps the untyped fallback would not narrow the built-ins' props.
 */
export type AnyComponent = BuiltinComponent | UnknownComponent;

const builtins: Record<BuiltinComponent['component'], true> = {
    TextInput: true,
    Textarea: true,
    Select: true,
    Toggle: true,
    DateTimePicker: true,
    NumberInput: true,
    Checkbox: true,
    Radio: true,
    DatePicker: true,
    Password: true,
    Hidden: true,
    Placeholder: true,
    Section: true,
    Grid: true,
};

export function isBuiltin(component: AnyComponent): component is BuiltinComponent {
    return Object.hasOwn(builtins, component.component);
}

/** A built-in that lays out other components, its `children`. */
export type LayoutComponent = Extract<BuiltinComponent, { component: 'Section' | 'Grid' }>;

/** A built-in field, which writes the column `name`. */
export type FieldComponent = Exclude<BuiltinComponent, LayoutComponent>;

export function isLayout(component: BuiltinComponent): component is LayoutComponent {
    return component.component === 'Section' || component.component === 'Grid';
}
