import type { BuiltinComponent, Component, CustomEntry, CustomField, CustomLayout } from './contract.gen';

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
    ToggleButtons: true,
    TagsInput: true,
    KeyValue: true,
    ColorPicker: true,
    TimePicker: true,
    CheckboxList: true,
    Fieldset: true,
    Group: true,
    Callout: true,
    Tabs: true,
    Tab: true,
    Wizard: true,
    Step: true,
    FileUpload: true,
    IconEntry: true,
    KeyValueEntry: true,
    ImageEntry: true,
    RepeatableEntry: true,
    RichEditor: true,
    MarkdownEditor: true,
    Repeater: true,
    Builder: true,
    Actions: true,
    DateRangePicker: true,
    Slider: true,
    CodeEditor: true,
    Flex: true,
    FusedGroup: true,
    EmptyState: true,
    Text: true,
    Icon: true,
    Image: true,
    UnorderedList: true,
    TreeSelect: true,
    ColorEntry: true,
    CodeEntry: true,
    OneTimeCodeInput: true,
    AiAccess: true,
};

export function isBuiltin(component: AnyComponent): component is BuiltinComponent {
    return Object.hasOwn(builtins, component.component);
}

/**
 * A built-in that lays out other components, its `children`: a layout, or a date range, whose children are the pickers
 * of its two ends, each a field of its own.
 */
export type LayoutComponent = Extract<
    BuiltinComponent,
    {
        component:
            | 'Section'
            | 'Grid'
            | 'Fieldset'
            | 'Group'
            | 'Flex'
            | 'FusedGroup'
            | 'Tabs'
            | 'Tab'
            | 'Wizard'
            | 'Step'
            | 'DateRangePicker';
    }
>;

/** A built-in entry, which shows the record's value under its `name` and writes nothing. */
export type EntryComponent = Extract<
    BuiltinComponent,
    {
        component:
            | 'TextEntry'
            | 'IconEntry'
            | 'KeyValueEntry'
            | 'ImageEntry'
            | 'RepeatableEntry'
            | 'ColorEntry'
            | 'CodeEntry';
    }
>;

/**
 * A built-in that shows content of its own, such as a callout, a row of actions, a placeholder, a prime (text, an
 * icon, an image or a list) or the user's AI access, and writes nothing.
 */
export type ContentComponent = Extract<
    BuiltinComponent,
    { component: 'Callout' | 'Actions' | 'EmptyState' | 'Text' | 'Icon' | 'Image' | 'UnorderedList' | 'AiAccess' }
>;

/** A built-in field, which writes the column `name`. */
export type FieldComponent = Exclude<BuiltinComponent, LayoutComponent | EntryComponent | ContentComponent>;

const layouts: Record<LayoutComponent['component'], true> = {
    Section: true,
    Grid: true,
    Fieldset: true,
    Group: true,
    Flex: true,
    FusedGroup: true,
    Tabs: true,
    Tab: true,
    Wizard: true,
    Step: true,
    DateRangePicker: true,
};

export function isLayout(component: BuiltinComponent): component is LayoutComponent {
    return Object.hasOwn(layouts, component.component);
}

/** Throws on a built-in that a renderer's switch has no case for, which `tsc` flags first through `never`. */
export function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}

/** Where a built-in sits in its parent's grid. A tab and a step have no place of their own. */
export function placement(component: BuiltinComponent) {
    return component.component === 'Tab' || component.component === 'Step' ? {} : component;
}

const entries: Record<EntryComponent['component'], true> = {
    TextEntry: true,
    IconEntry: true,
    KeyValueEntry: true,
    ImageEntry: true,
    RepeatableEntry: true,
    ColorEntry: true,
    CodeEntry: true,
};

export function isEntry(component: BuiltinComponent): component is EntryComponent {
    return Object.hasOwn(entries, component.component);
}

const contents: Record<ContentComponent['component'], true> = {
    Callout: true,
    Actions: true,
    EmptyState: true,
    Text: true,
    Icon: true,
    Image: true,
    UnorderedList: true,
    AiAccess: true,
};

export function isContent(component: BuiltinComponent): component is ContentComponent {
    return Object.hasOwn(contents, component.component);
}

/** A field that a component of the host's asset module renders (`halogen::custom::CustomField`). */
export function isCustomField(component: AnyComponent): component is CustomField {
    return !isBuiltin(component) && component.custom === 'field';
}

/** An entry that a component of the host's asset module renders (`halogen::custom::CustomEntry`). */
export function isCustomEntry(component: AnyComponent): component is CustomEntry {
    return !isBuiltin(component) && component.custom === 'entry';
}

/** A layout that a component of the host's asset module draws around its children (`halogen::custom::CustomLayout`). */
export function isCustomLayout(component: AnyComponent): component is CustomLayout {
    return !isBuiltin(component) && component.custom === 'layout';
}

/** A field of a form, which writes the column `name`: a built-in, or one that the host renders. */
export type FormField = FieldComponent | CustomField;

/** The fields that a View page can show as read-only values; the others show their disabled control. */
export type PresentedField = Exclude<
    FieldComponent,
    { component: 'Hidden' | 'FileUpload' | 'Repeater' | 'Builder' | 'Slider' }
>;

/**
 * Whether the View page shows the field as its read-only value, as an entry would. A field with affix actions, such as
 * a copy button, keeps its read-only control, which holds them.
 */
export function isPresented(component: FieldComponent): component is PresentedField {
    if ('suffixActions' in component && component.suffixActions?.length) return false;
    if ('prefixActions' in component && component.prefixActions?.length) return false;
    switch (component.component) {
        case 'Hidden':
        case 'FileUpload':
        case 'Repeater':
        case 'Builder':
        case 'Slider':
            return false;
        // A rich editor's JSON document has no HTML to show, so it keeps its editor.
        case 'RichEditor':
            return !component.json;
        default:
            return true;
    }
}
