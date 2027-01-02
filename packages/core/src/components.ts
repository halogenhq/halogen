import type {
    BuiltinColumn,
    BuiltinComponent,
    BuiltinFilter,
    Column,
    Component,
    CustomEntry,
    CustomField,
    CustomLayout,
    FieldBase,
    LayoutRelationship,
    Operation,
    Status,
    TextEntry,
} from './contract.gen';
import type { MessageKey } from './i18n';
import { sameItems } from './json';

export const BUILTINS = [
    'TextInput',
    'Textarea',
    'Select',
    'Toggle',
    'DateTimePicker',
    'Checkbox',
    'Radio',
    'Hidden',
    'TextEntry',
    'Section',
    'Grid',
    'ToggleButtons',
    'TagsInput',
    'KeyValue',
    'ColorPicker',
    'IconPicker',
    'PhoneInput',
    'TimePicker',
    'CheckboxList',
    'Fieldset',
    'Group',
    'Callout',
    'Tabs',
    'Tab',
    'Wizard',
    'Step',
    'FileUpload',
    'IconEntry',
    'KeyValueEntry',
    'FileEntry',
    'ImageEntry',
    'RepeatableEntry',
    'RichEditor',
    'MarkdownEditor',
    'Repeater',
    'Builder',
    'Actions',
    'DateRangePicker',
    'Slider',
    'CodeEditor',
    'Flex',
    'FusedGroup',
    'EmptyState',
    'Text',
    'Icon',
    'Image',
    'UnorderedList',
    'TreeSelect',
    'ColorEntry',
    'CodeEntry',
    'OneTimeCodeInput',
    'AiAccess',
    'ProgressEntry',
    'SparklineEntry',
] as const satisfies readonly BuiltinComponent['component'][];

const builtinColumns: Record<BuiltinColumn['component'], true> = {
    TextColumn: true,
    IconColumn: true,
    ImageColumn: true,
    ColorColumn: true,
    ToggleColumn: true,
    CheckboxColumn: true,
    SelectColumn: true,
    TextInputColumn: true,
    ProgressColumn: true,
    SparklineColumn: true,
};

// No host's or plugin's filter takes one of these names.
const builtinFilters: Record<BuiltinFilter['component'], true> = {
    TernaryFilter: true,
    TrashedFilter: true,
    SelectFilter: true,
    QueryFilter: true,
    QueryBuilder: true,
    DateFilter: true,
};

export function isBuiltinFilterName(name: string): name is BuiltinFilter['component'] {
    return Object.hasOwn(builtinFilters, name);
}

/** @internal */
export function isBuiltinColumn(column: Column): column is BuiltinColumn {
    return Object.hasOwn(builtinColumns, column.component);
}

export function isBuiltinName(name: string): boolean {
    return (
        (BUILTINS as readonly string[]).includes(name) ||
        Object.hasOwn(builtinColumns, name) ||
        isBuiltinFilterName(name)
    );
}

// A component's props narrow only once `isBuiltin` has split the built-ins from the untyped fallback.
/** @internal */
export function isBuiltin(component: Component | RelatedRecord): component is BuiltinComponent {
    return (BUILTINS as readonly string[]).includes(component.component);
}

// A date range lays out the pickers of its two ends, each a field of its own.
const LAYOUTS = [
    'Section',
    'Grid',
    'Fieldset',
    'Group',
    'Flex',
    'FusedGroup',
    'Tabs',
    'Tab',
    'Wizard',
    'Step',
    'DateRangePicker',
] as const satisfies readonly BuiltinComponent['component'][];

/** @internal */
export type LayoutComponent = Extract<BuiltinComponent, { component: (typeof LAYOUTS)[number] }>;

const ENTRIES = [
    'TextEntry',
    'IconEntry',
    'KeyValueEntry',
    'FileEntry',
    'ImageEntry',
    'RepeatableEntry',
    'ColorEntry',
    'CodeEntry',
    'ProgressEntry',
    'SparklineEntry',
] as const satisfies readonly BuiltinComponent['component'][];

/** @internal */
export type EntryComponent = Extract<BuiltinComponent, { component: (typeof ENTRIES)[number] }>;

const CONTENTS = [
    'Callout',
    'Actions',
    'EmptyState',
    'Text',
    'Icon',
    'Image',
    'UnorderedList',
    'AiAccess',
] as const satisfies readonly BuiltinComponent['component'][];

/** @internal */
export type ContentComponent = Extract<BuiltinComponent, { component: (typeof CONTENTS)[number] }>;

// The content without actions, which an infolist shows too.
/** @internal */
export type StaticContent = Exclude<ContentComponent, { component: 'Actions' | 'AiAccess' }>;

/** @internal */
export type FieldComponent = Exclude<BuiltinComponent, LayoutComponent | EntryComponent | ContentComponent>;

/** @internal */
export function isLayout(component: BuiltinComponent): component is LayoutComponent {
    return (LAYOUTS as readonly string[]).includes(component.component);
}

/** @internal */
export function isEntry(component: BuiltinComponent): component is EntryComponent {
    return (ENTRIES as readonly string[]).includes(component.component);
}

/** @internal */
export function isContent(component: BuiltinComponent): component is ContentComponent {
    return (CONTENTS as readonly string[]).includes(component.component);
}

/** @internal */
export function isStaticContent(component: BuiltinComponent): component is StaticContent {
    return isContent(component) && component.component !== 'Actions' && component.component !== 'AiAccess';
}

// The default case of a renderer's switch, which `tsc` flags first through `never`.
/** @internal */
export function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}

// How many of an infolist's columns an entry without a `columnSpan` spans: a short fact one, so that facts pair up, and
// what may be long all of them.
/** @internal */
export function entrySpan(component: EntryComponent): 1 | 'full' {
    switch (component.component) {
        case 'TextEntry':
            return component.html || component.list || component.bulleted || component.lineClamp ? 'full' : 1;
        case 'IconEntry':
        case 'ColorEntry':
        case 'ImageEntry':
        case 'ProgressEntry':
        case 'SparklineEntry':
            return 1;
        case 'KeyValueEntry':
        case 'RepeatableEntry':
        case 'CodeEntry':
        case 'FileEntry':
            return 'full';
        default:
            return unreachable(component);
    }
}

// A tab and a step have no place of their own in their parent's grid.
/** @internal */
export function placement(component: BuiltinComponent) {
    return component.component === 'Tab' || component.component === 'Step' ? {} : component;
}

/** @internal */
export function isCustomField(component: Component | RelatedRecord): component is CustomField {
    return !isBuiltin(component) && 'custom' in component && component.custom === 'field';
}

/** @internal */
export function isCustomEntry(component: Component): component is CustomEntry {
    return !isBuiltin(component) && component.custom === 'entry';
}

/** @internal */
export function isCustomLayout(component: Component): component is CustomLayout {
    return !isBuiltin(component) && component.custom === 'layout';
}

// A layout whose fields are those of one related record.
/** @internal */
export type RelatedLayout = Extract<LayoutComponent, { component: 'Fieldset' | 'Group' }> & {
    relationship: LayoutRelationship;
};

/** @internal */
export function isRelated(component: BuiltinComponent): component is RelatedLayout {
    return (component.component === 'Fieldset' || component.component === 'Group') && !!component.relationship;
}

// The field that such a layout is in its form, whose value is an object of the record's, by its fields' names. `key`
// names the one that holds the record's key.
export type RelatedRecord = FieldBase & { component: 'RelatedRecord'; key: string; children: Component[] };

function relatedRecord({ relationship, children, hiddenOn, visibleWhen, hiddenWhen }: RelatedLayout): RelatedRecord {
    return {
        component: 'RelatedRecord',
        ...relationship,
        required: false,
        children,
        ...(hiddenOn && { hiddenOn }),
        ...(visibleWhen && { visibleWhen }),
        ...(hiddenWhen && { hiddenWhen }),
    };
}

/** @internal */
export function isRelatedRecord(field: FormField): field is RelatedRecord {
    return field.component === 'RelatedRecord' && !isCustomField(field);
}

export type FormField = FieldComponent | RelatedRecord | CustomField;

// The fields that a View page can show as read-only values; the others show their disabled control.
/** @internal */
export type PresentedField = Exclude<
    FieldComponent,
    { component: 'Hidden' | 'FileUpload' | 'Repeater' | 'Builder' | 'Slider' }
>;

// A field with affix actions, such as a copy button, keeps its read-only control, which holds them.
/** @internal */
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
        // A related value's options are the record's, and others those of other fields' values, which the field loads to
        // label its choice.
        case 'CheckboxList':
            return !component.recordOptions && component.optionsFrom === undefined;
        case 'Radio':
        case 'ToggleButtons':
            return component.optionsFrom === undefined;
        default:
            return true;
    }
}

// Without an `operation`, the components that every page shows.
/** @internal */
export function shownComponents(components: Component[], operation?: Operation) {
    return components.filter(
        (component) =>
            !(
                operation &&
                'hiddenOn' in component &&
                Array.isArray(component.hiddenOn) &&
                component.hiddenOn.includes(operation)
            ),
    );
}

// `components` for values that the server didn't render: their entries show Markdown and HTML as text. With `isText`, only
// those that it names, and all those of an item or a related record, whose values are always as the form holds them.
/** @internal */
export function entriesAsText(components: Component[], isText?: (entry: TextEntry) => boolean): Component[] {
    const shown = components.map((component): Component => {
        if (!isBuiltin(component) && !isCustomLayout(component)) return component;
        if (component.component === 'TextEntry' && 'html' in component) {
            return isText?.(component) === false ? component : { ...component, html: undefined };
        }
        if (isBuiltin(component) && component.component === 'Builder') {
            const blocks = component.blocks.map((block) => withChildren(block, entriesAsText(block.children)));
            return sameItems(blocks, component.blocks) ? component : { ...component, blocks };
        }
        // The server renders the items of a repeatable entry with it.
        if (!('children' in component) || (isText && component.component === 'RepeatableEntry')) return component;
        const isNested = isBuiltin(component) && (component.component === 'Repeater' || isRelated(component));
        return withChildren(component, entriesAsText(component.children, isNested ? undefined : isText));
    });
    return sameItems(shown, components) ? components : shown;
}

function withChildren<T extends { children: Component[] }>(parent: T, children: Component[]): T {
    return children === parent.children ? parent : { ...parent, children };
}

// `components` for the values that the server sent for `operation`'s page, which has no state of an entry that it hides. On
// create and edit, a field that shows keeps its own value there, so the entry of its name shows the HTML of the record's
// `$html`, which has the names `rendered`, and text without one.
/** @internal */
export function entriesBesideFields(
    components: Component[],
    operation: Operation,
    rendered: readonly string[] = [],
): Component[] {
    const fields = new Set(operation === 'view' ? [] : shownFields(components, operation).map(({ name }) => name));
    return entriesAsText(
        components,
        ({ name, hiddenOn }) => (fields.has(name) && !rendered.includes(name)) || !!hiddenOn?.includes(operation),
    );
}

// The fields inside layouts too, built-ins and the host's. Entries write nothing, and the fields of a repeater's items
// or of a related record's layout are their own, not the form's.
/** @internal */
export function shownFields(components: Component[], operation?: Operation): FormField[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (isCustomField(component)) return [component];
        if (isCustomLayout(component)) return shownFields(component.children, operation);
        if (!isBuiltin(component) || isEntry(component) || isContent(component)) return [];
        if (!isLayout(component)) return [component];
        return isRelated(component) ? [relatedRecord(component)] : shownFields(component.children, operation);
    });
}

// What screen readers hear before a callout's heading.
/** @internal */
export const statusLabels: Record<Status, MessageKey> = {
    success: 'forms.callout.statuses.success',
    warning: 'forms.callout.statuses.warning',
    danger: 'forms.callout.statuses.danger',
    info: 'forms.callout.statuses.info',
};

// Whether a wizard shows the form's buttons, inside layouts or not.
/** @internal */
export function hasWizard(components: Component[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
