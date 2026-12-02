import type { BuiltinComponent, Component } from './schema.gen';

/**
 * Any component a form holds: a built-in, or one that no built-in renders, such as a plugin's, whose props are
 * untyped JSON. Narrow it with `isBuiltin` first, then `switch` on `component`: a union that keeps the untyped
 * fallback would not narrow the built-ins' props.
 */
export type AnyComponent = BuiltinComponent | Component;

const builtins: Record<BuiltinComponent['component'], true> = {
    TextInput: true,
    Textarea: true,
    Select: true,
    Toggle: true,
    DateTimePicker: true,
    Checkbox: true,
    Radio: true,
    Hidden: true,
    TextEntry: true,
    Section: true,
    Grid: true,
    Tabs: true,
    Tab: true,
    Wizard: true,
    Step: true,
};

export function isBuiltin(component: AnyComponent): component is BuiltinComponent {
    return Object.hasOwn(builtins, component.component);
}

/** A built-in that lays out other components, its `children`. */
export type LayoutComponent = Extract<
    BuiltinComponent,
    { component: 'Section' | 'Grid' | 'Tabs' | 'Tab' | 'Wizard' | 'Step' }
>;

const layouts: Record<LayoutComponent['component'], true> = {
    Section: true,
    Grid: true,
    Tabs: true,
    Tab: true,
    Wizard: true,
    Step: true,
};

/** A built-in entry, which shows the record's value under its `name` and writes nothing. */
export type EntryComponent = Extract<BuiltinComponent, { component: 'TextEntry' }>;

/** A built-in field, which writes the column `name`. */
export type FieldComponent = Exclude<BuiltinComponent, LayoutComponent | EntryComponent>;

export function isLayout(component: BuiltinComponent): component is LayoutComponent {
    return Object.hasOwn(layouts, component.component);
}

export function isEntry(component: BuiltinComponent): component is EntryComponent {
    return component.component === 'TextEntry';
}
