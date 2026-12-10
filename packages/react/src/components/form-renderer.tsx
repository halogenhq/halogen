import {
    chosenOptionLabel,
    descriptionId,
    errorId,
    fieldState,
    hasError,
    hintId,
    isBuiltin,
    isContent,
    isCustomEntry,
    isCustomField,
    isDisabled,
    isEntry,
    isLayout,
    isPresented,
    shownComponents,
    shownFields,
    siblingChoices,
    type AnyComponent,
    type Responsive,
    type BuiltinComponent,
    type ColumnSpan,
    type ContentComponent,
    type CustomField,
    type CustomFieldProps,
    type DateRangePicker,
    type FieldBase,
    type FieldComponent,
    type FieldState,
    type FileUrls,
    type Flex,
    type FormField,
    type FormStore,
    type LayoutComponent,
    type Operation,
    type OptionLabels,
    type Tab,
} from '@halogenhq/core';
import { pageCards } from '@halogenhq/core/page-cards';
import type { UploadTarget } from '@halogenhq/core/upload';
import { router } from '@inertiajs/react';
import { cn } from 'cn';
import { lazy, useEffect, useRef, type ComponentType } from 'react';
import { Suspense } from '@/components/suspense';
import * as checkbox from '@/components/fields/checkbox';
import { FieldHeading, FieldHelperText, hasHelperText, hasHint } from '@/components/fields/field-label';
import { ActionsRow, FormActionsProvider } from '@/components/fields/form-actions';
import * as grid from '@/components/fields/grid';
import * as section from '@/components/fields/section';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import { HostComponent, UnknownComponent } from '@/components/host-component';
import * as callout from '@/components/layouts/callout';
import * as content from '@/components/layouts/content';
import * as fieldset from '@/components/layouts/fieldset';
import * as flex from '@/components/layouts/flex';
import * as fusedGroup from '@/components/layouts/fused-group';
import { TableOfContents } from '@/components/layouts/table-of-contents';
import { Field, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useFocusFirstError } from '@/hooks/use-focus-first-error';
import { useLiveField } from '@/hooks/use-live-field';
import { useTranslator } from '@/lib/i18n';

type Props = {
    store: FormStore;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship fields have chosen, by field. */
    optionLabels?: OptionLabels;
    /** The URLs that the record's entries link to, by name. */
    entryUrls?: Record<string, string>;
    /** The form's `columns`, or for components without a form's schema, as an action's modal, `formColumns`. */
    columns?: Responsive<number>;
    /** The route key of the record being edited, which a relationship select that ignores it leaves out. */
    recordKey?: string;
    /**
     * What the form's file fields upload for: a resource's form or a schema page's, or an action's modal; and the URLs
     * of the files that the record holds, by field path. A form without it, such as a relation manager's, can't upload.
     */
    files?: { target: UploadTarget; urls?: FileUrls };
    /** Whether the form lists its sections above its components, with a link to each (`Form::table_of_contents`). */
    tableOfContents?: boolean;
    /**
     * Whether the form is a page's, which shows its components in cards: its sections are cards, and the components
     * between them sit in a card of their own, so that nothing stands loose on the page.
     */
    fillsPage?: boolean;
};

/** What every component of the form renders with, inside layouts or not: its columns at each container size. */
type Context = Required<Omit<Props, 'columns' | 'recordKey' | 'files' | 'tableOfContents' | 'fillsPage'>> & {
    columns: grid.PerSize<number>;
    recordKey?: string;
    files?: Props['files'];
    /** What the ids of the controls start with: a repeater item's path, such as `members.0.`. */
    idPrefix?: string;
    /**
     * What the fields' paths in the form's schema start with, which their uploads, option searches and option labels
     * name them by: a repeater's items', such as `speakers.`, or a builder's blocks' of one type, as `sections.sponsor.`,
     * which every item shares.
     */
    fieldPath?: string;
    /** The values of the other items of the list that the components fill an item of, of the same type of block. */
    siblings?: Record<string, unknown>[];
    /** Whether a layout around the components puts their fields' labels beside their inputs. */
    inlineLabel?: boolean;
    /** Whether the components are inside a card, where a section is drawn flat rather than as a card of its own. */
    nested?: boolean;
    /** Whether the fields are fused into one control, where each one's label is for screen readers alone. */
    fused?: boolean;
};

/**
 * The columns of components that come without a form's schema, as an action's modal does: those that a bare
 * `columns(2)` gives a form, as many of two as keep 14rem each.
 */
const formColumns: Responsive<number> = { default: 1, md: 2 };

const settled: FieldState = { hidden: false, required: false, disabled: false };

// A text input, a textarea, a checkbox and a toggle, the light layouts and the content render with the form. Every
// other control, the tabs and the wizard load on first use, each from a chunk of its own, as do the entries and the
// View page's values, so that a form loads only what its schema draws: the login form, a text input and a checkbox,
// loads none of them. `preload` starts every chunk that a form draws as it mounts, nested ones included, so that a
// field inside a lazy layout doesn't wait for the layout's chunk first.
const chunks = {
    Select: () => import('@/components/fields/select'),
    TreeSelect: () => import('@/components/fields/tree-select'),
    DateTimePicker: () => import('@/components/fields/date-time-picker'),
    DateRangePicker: () => import('@/components/fields/date-range-picker'),
    TimePicker: () => import('@/components/fields/time-picker'),
    CheckboxList: () => import('@/components/fields/checkbox-list'),
    Radio: () => import('@/components/fields/radio'),
    ToggleButtons: () => import('@/components/fields/toggle-buttons'),
    TagsInput: () => import('@/components/fields/tags-input'),
    KeyValue: () => import('@/components/fields/key-value'),
    ColorPicker: () => import('@/components/fields/color-picker'),
    OneTimeCodeInput: () => import('@/components/fields/one-time-code-input'),
    Slider: () => import('@/components/fields/slider'),
    FileUpload: () => import('@/components/fields/file-upload'),
    Repeater: () => import('@/components/fields/repeater'),
    Builder: () => import('@/components/fields/builder'),
    // TipTap and ProseMirror, marked and DOMPurify, and CodeMirror bring their weight to these.
    RichEditor: () => import('@/components/fields/rich-editor'),
    MarkdownEditor: () => import('@/components/fields/markdown-editor'),
    CodeEditor: () => import('@/components/fields/code-editor'),
    Tabs: () => import('@/components/layouts/tabs'),
    Wizard: () => import('@/components/layouts/wizard'),
    // Only the profile places the user's AI access.
    AiAccess: () => import('@/components/ai-access'),
} satisfies Partial<Record<BuiltinComponent['component'], () => Promise<unknown>>>;
const entryChunk = () => import('@/components/entries/entry');
const valueChunk = () => import('@/components/entries/field-value');

/** The component that `load`'s module exports as `name`, loaded on first use. */
function lazyExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(load: () => Promise<M>, name: K) {
    return lazy(() => load().then((module) => ({ default: module[name] })));
}

const SelectField = lazyExport(chunks.Select, 'SelectField');
const TreeSelectField = lazyExport(chunks.TreeSelect, 'TreeSelectField');
const DateTimePickerField = lazyExport(chunks.DateTimePicker, 'DateTimePickerField');
const DateRangePickerField = lazyExport(chunks.DateRangePicker, 'DateRangePickerField');
const TimePickerField = lazyExport(chunks.TimePicker, 'TimePickerField');
const CheckboxListField = lazyExport(chunks.CheckboxList, 'CheckboxListField');
const RadioField = lazyExport(chunks.Radio, 'RadioField');
const ToggleButtonsField = lazyExport(chunks.ToggleButtons, 'ToggleButtonsField');
const TagsInputField = lazyExport(chunks.TagsInput, 'TagsInputField');
const KeyValueField = lazyExport(chunks.KeyValue, 'KeyValueField');
const ColorPickerField = lazyExport(chunks.ColorPicker, 'ColorPickerField');
const OneTimeCodeInputField = lazyExport(chunks.OneTimeCodeInput, 'OneTimeCodeInputField');
const SliderField = lazyExport(chunks.Slider, 'SliderField');
const FileUploadField = lazyExport(chunks.FileUpload, 'FileUploadField');
const RepeaterField = lazyExport(chunks.Repeater, 'RepeaterField');
const BuilderField = lazyExport(chunks.Builder, 'BuilderField');
const RichEditorField = lazyExport(chunks.RichEditor, 'RichEditorField');
const AiAccessContent = lazyExport(chunks.AiAccess, 'AiAccessContent');
const MarkdownEditorField = lazyExport(chunks.MarkdownEditor, 'MarkdownEditorField');
const CodeEditorField = lazyExport(chunks.CodeEditor, 'CodeEditorField');
const TabsLayout = lazyExport(chunks.Tabs, 'TabsLayout');
const WizardLayout = lazyExport(chunks.Wizard, 'WizardLayout');
const EntryView = lazyExport(entryChunk, 'EntryView');
const FieldValue = lazyExport(valueChunk, 'FieldValue');

/**
 * Starts loading the chunk of each component among `components` and their children that renders from a chunk of its
 * own: on a View page, a field that shows its value loads the values' chunk rather than its control's.
 */
function preload(components: AnyComponent[], operation: Operation) {
    for (const component of components) {
        if (!isBuiltin(component)) continue;
        if (isEntry(component)) void entryChunk();
        else if (operation === 'view' && !isLayout(component) && !isContent(component) && isPresented(component))
            void valueChunk();
        else if (Object.hasOwn(chunks, component.component)) void chunks[component.component as keyof typeof chunks]();
        if ('children' in component) preload(component.children, operation);
        if (component.component === 'Builder') for (const block of component.blocks) preload(block.children, operation);
    }
}

/**
 * Renders the store's form. Each field shows its value in the store and writes it back, and the store evaluates the
 * fields' `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen` as the user edits it, without a request. A
 * conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
 * validate it. Layouts nest components in their `children`, whose fields the form submits as its own, and a layout
 * hides while its conditions hide it or every one of its components hides. Entries show the record's value under
 * their name, and submit nothing. The host's fields and entries render the components that its asset modules
 * register. The first field with `autofocus` takes the focus when the page opens, and a submit that fails validation
 * focuses the first invalid field. A live field sends the form's state to the server as it changes, and shows what its
 * `after_state_updated` answers: the values it set, and the options of a select it replaced. A field's actions, a row
 * of actions, and a section's and a callout's actions run on the store's state (see `FormStore.runAction`).
 */
export function FormRenderer({
    store,
    resourceUrl,
    optionLabels = {},
    entryUrls = {},
    columns = formColumns,
    recordKey,
    files,
    tableOfContents,
    fillsPage,
}: Props) {
    const context: Context = {
        store,
        resourceUrl,
        optionLabels,
        entryUrls,
        columns: grid.gridColumns(columns),
        recordKey,
        files,
    };
    const root = useRef<HTMLDivElement>(null);
    useFocusFirstError(root, store.processing, store.errors);
    useAutofocus(store.operation === 'view' ? undefined : store.fields.find((field) => field.autofocus)?.name);
    useEffect(() => preload(store.components, store.operation), [store.components, store.operation]);
    const form = (
        <grid.GridLayout ref={root} columns={context.columns} data-halogen-form="">
            {fillsPage ? (
                <Cards components={store.components} context={context} />
            ) : (
                <Items components={store.components} columns={context.columns} fallback="full" context={context} />
            )}
        </grid.GridLayout>
    );
    return (
        <FormActionsProvider value={store}>
            {tableOfContents ? (
                <div className="flex flex-col gap-sections">
                    <TableOfContents headings={sectionHeadings(store.components, context)} />
                    {form}
                </div>
            ) : (
                form
            )}
        </FormActionsProvider>
    );
}

/**
 * The components of a grid of `columns` columns at each container size. Each spans its `columnSpan`, or else `fallback`,
 * from its `columnStart`. In the row of a `flex`, each takes its place in the row instead.
 */
function Items({
    components,
    columns,
    fallback,
    context,
    flex: row,
}: {
    components: AnyComponent[];
    columns: grid.PerSize<number>;
    fallback: ColumnSpan;
    context: Context;
    flex?: Flex;
}) {
    const { operation, states } = context.store;
    const place = (component: AnyComponent) =>
        row
            ? { className: flex.flexItem(row, component as { grow?: boolean | null }), style: undefined }
            : grid.gridItem(columns, isBuiltin(component) ? placement(component) : component, fallback);
    return shownComponents(components, operation).map((component, index) => {
        if (isCustomField(component)) {
            const state = states.get(component.name) ?? settled;
            const span = place(component);
            return (
                <div
                    key={component.name}
                    hidden={state.hidden}
                    className={cn('min-w-0', inlineLabel(component, context), span.className)}
                    style={span.style}
                >
                    <HostField
                        component={inGroup(onPage(component, operation, state.required), context)}
                        state={state}
                        context={context}
                    />
                </div>
            );
        }
        if (isCustomEntry(component)) {
            const span = place(component);
            return (
                <div key={`entry-${component.name}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <Suspense fallback={<Skeleton className="h-(--control-h)" />}>
                        <EntryView
                            component={component}
                            value={context.store.record?.[component.name]}
                            url={context.entryUrls[component.name]}
                        />
                    </Suspense>
                </div>
            );
        }
        if (!isBuiltin(component)) {
            return (
                <div key={index} className="col-span-full">
                    <UnknownComponent name={component.component} />
                </div>
            );
        }
        const span = place(component);
        // A layout or a content component that its conditions hide stays mounted, as its fields, which carry the
        // conditions too.
        if (isLayout(component)) {
            return (
                <div
                    key={`layout-${index}`}
                    hidden={isHidden(component, context)}
                    className={cn('min-w-0', span.className)}
                    style={span.style}
                >
                    <Layout
                        component={component}
                        context={
                            'inlineLabel' in component && component.inlineLabel
                                ? { ...context, inlineLabel: true }
                                : context
                        }
                    />
                </div>
            );
        }
        if (isContent(component)) {
            return (
                <div
                    key={`content-${index}`}
                    hidden={isHiddenByConditions(component, context.store.submitted)}
                    className={cn('min-w-0', span.className)}
                    style={span.style}
                >
                    <Content component={component} />
                </div>
            );
        }
        if (isEntry(component)) {
            return (
                <div key={`entry-${component.name}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <Suspense fallback={<Skeleton className="h-(--control-h)" />}>
                        <EntryView
                            component={component}
                            value={context.store.record?.[component.name]}
                            url={context.entryUrls[component.name]}
                        />
                    </Suspense>
                </div>
            );
        }
        // The store carries a `Hidden` field's value, which nothing shows.
        if (component.component === 'Hidden') return null;
        const state = states.get(component.name) ?? settled;
        return (
            <div
                key={component.name}
                hidden={state.hidden}
                className={cn('min-w-0', inlineLabel(component, context), span.className)}
                style={span.style}
            >
                <BuiltinField
                    component={inGroup(onPage(component, operation, state.required), context)}
                    state={state}
                    context={context}
                />
            </div>
        );
    });
}

/**
 * The components of a page's form in cards (core's `pageCards`): the components that draw their own card show as they
 * are, and each run of the components between them sits in a card of its own, in the form's columns, where a section
 * is drawn flat.
 */
function Cards({ components, context }: { components: AnyComponent[]; context: Context }) {
    return pageCards(components, context.store.operation).map((card, index) =>
        card.framed ? (
            <Items
                key={index}
                components={card.components}
                columns={context.columns}
                fallback="full"
                context={context}
            />
        ) : (
            <div
                key={index}
                hidden={card.components.every((component) => isHidden(component, context))}
                className="col-span-full min-w-0"
            >
                <div className="section-card">
                    <div className="section-body">
                        <grid.GridLayout columns={context.columns}>
                            <Items
                                components={card.components}
                                columns={context.columns}
                                fallback="full"
                                context={{ ...context, nested: true }}
                            />
                        </grid.GridLayout>
                    </div>
                </div>
            </div>
        ),
    );
}

/**
 * A section's, a tab's and a wizard step's components are laid out in the form's columns unless they set their own,
 * and those of a grid, a group, a fieldset or fused fields in their own, taking one column each by default. A flex
 * puts its components in a row, a group has no chrome, and a section inside a card is drawn flat.
 */
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    const { operation, errors } = context.store;
    const laidOut = (
        children: AnyComponent[],
        own: Responsive<number> | undefined,
        context: Context,
        className?: string,
    ) => {
        const columns = own && Object.keys(own).length > 0 ? grid.gridColumns(own) : context.columns;
        return (
            <grid.GridLayout columns={columns} className={className}>
                <Items
                    components={children}
                    columns={columns}
                    fallback={columns === context.columns ? 'full' : 1}
                    context={context}
                />
            </grid.GridLayout>
        );
    };
    const ownColumns = (children: AnyComponent[], columns: Responsive<number> | undefined, inner = context) => {
        const all = grid.gridColumns(columns ?? {});
        return (
            <grid.GridLayout columns={all}>
                <Items components={children} columns={all} fallback={1} context={inner} />
            </grid.GridLayout>
        );
    };
    const invalidFields = (children: AnyComponent[]) =>
        shownFields(children, operation).filter(({ name }) => hasError(errors, name)).length;
    switch (component.component) {
        case 'Section': {
            const { saveAlone, processing, uploading } = context.store;
            const fields = shownFields(component.children, operation).map(({ name }) => name);
            return (
                <section.SectionLayout
                    component={component}
                    invalid={invalidFields(component.children) > 0}
                    onSave={saveAlone && (() => saveAlone(fields))}
                    saving={processing || uploading}
                    nested={context.nested}
                >
                    {laidOut(component.children, component.columns, { ...context, nested: true })}
                </section.SectionLayout>
            );
        }
        case 'Grid':
        case 'Group':
            return ownColumns(component.children, component.columns);
        case 'Flex':
            return (
                <flex.FlexLayout component={component}>
                    <Items
                        components={component.children}
                        columns={context.columns}
                        fallback="full"
                        context={context}
                        flex={component}
                    />
                </flex.FlexLayout>
            );
        case 'Fieldset':
            return (
                <fieldset.FieldsetLayout component={component}>
                    {ownColumns(component.children, component.columns)}
                </fieldset.FieldsetLayout>
            );
        case 'FusedGroup': {
            const fused = { ...context, fused: true };
            return (
                <fusedGroup.FusedGroupLayout
                    component={component}
                    errors={shownFields(component.children, operation).flatMap(({ name }) =>
                        hasError(errors, name) ? [errors[name]] : [],
                    )}
                >
                    {ownColumns(component.children, component.columns ?? { default: component.children.length }, fused)}
                </fusedGroup.FusedGroupLayout>
            );
        }
        case 'Tabs': {
            const contained = component.contained ?? true;
            const inner = contained ? { ...context, nested: true } : context;
            return (
                <Suspense fallback={<LayoutPlaceholder />}>
                    <TabsLayout
                        component={component}
                        tabs={shownComponents(component.children as AnyComponent[], operation)
                            .filter(
                                (child): child is Extract<BuiltinComponent, { component: 'Tab' }> =>
                                    child.component === 'Tab',
                            )
                            .filter((tab) => !isHidden(tab, context))
                            .map((tab) => ({
                                tab,
                                errors: invalidFields(tab.children),
                                count: badgeCount(tab, context),
                            }))}
                        renderTab={(tab) => laidOut(tab.children, tab.columns, inner)}
                    />
                </Suspense>
            );
        }
        case 'Wizard':
            return (
                <Suspense fallback={<LayoutPlaceholder />}>
                    <WizardLayout
                        component={component}
                        operation={operation}
                        steps={shownComponents(component.children as AnyComponent[], operation)
                            .filter(
                                (child): child is Extract<BuiltinComponent, { component: 'Step' }> =>
                                    child.component === 'Step',
                            )
                            .filter((step) => !isHidden(step, context))
                            .map((step) => ({
                                step,
                                fields: shownFields(step.children, operation).map(({ name }) => name),
                                errors: invalidFields(step.children),
                            }))}
                        renderStep={(step) => laidOut(step.children, step.columns, context)}
                        validate={context.store.validate}
                        validating={context.store.validating}
                        processing={context.store.processing}
                    />
                </Suspense>
            );
        case 'DateRangePicker':
            return <RangeField component={component} context={context} />;
        // Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are.
        case 'Tab':
        case 'Step':
            return laidOut(component.children, component.columns, context);
        default:
            return unreachable(component);
    }
}

/** A content component: a callout, a row of actions, a placeholder, a prime, or the user's AI access. */
function Content({ component }: { component: ContentComponent }) {
    switch (component.component) {
        case 'Callout':
            return <callout.CalloutView component={component} />;
        case 'Actions':
            return <ActionsRow actions={component.actions} />;
        case 'EmptyState':
            return <content.EmptyStateView component={component} />;
        case 'Text':
            return <content.TextView component={component} />;
        case 'Icon':
            return <content.IconView component={component} />;
        case 'Image':
            return <content.ImageView component={component} />;
        case 'UnorderedList':
            return <content.UnorderedListView component={component} />;
        case 'AiAccess':
            return (
                <Suspense fallback={null}>
                    <AiAccessContent />
                </Suspense>
            );
        default:
            return unreachable(component);
    }
}

/**
 * A date range: the pickers of its two ends, which its `children` hold, each a field of the store that writes its own
 * column and shows its own error.
 */
function RangeField({ component, context }: { component: DateRangePicker; context: Context }) {
    const [start, end] = component.children.filter(
        (child): child is PickerComponent => isBuiltin(child) && child.component === 'DateTimePicker',
    );
    const startEnd = useRangeEnd(start, context);
    const endEnd = useRangeEnd(end, context);
    return (
        <Suspense
            fallback={
                <FieldSet className="gap-2">
                    <FieldLegend variant="label">{component.label}</FieldLegend>
                    <ControlPlaceholder />
                </FieldSet>
            }
        >
            <DateRangePickerField component={component} start={startEnd} end={endEnd} />
        </Suspense>
    );
}

type PickerComponent = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

/** The props of a range's end: its picker as the page shows it, with what writes its column. */
function useRangeEnd(component: PickerComponent, context: Context) {
    const { operation, states } = context.store;
    const state = states.get(component.name) ?? settled;
    const live = useLiveField(context.store, component);
    const onPageComponent = onPage(component, operation, state.required);
    return { component: onPageComponent, ...controlProps(onPageComponent, state, context, false, live) };
}

/** Where a built-in sits in its parent's grid. A tab and a step have no place of their own. */
function placement(component: BuiltinComponent) {
    return component.component === 'Tab' || component.component === 'Step' ? {} : component;
}

/**
 * Whether the page hides `component` now: a field that its state hides, a layout or a content component that its
 * conditions hide, and a layout every one of whose components hides, so that no empty layout shows.
 */
function isHidden(component: AnyComponent, context: Context): boolean {
    const { states, submitted, operation } = context.store;
    if (isCustomField(component)) return states.get(component.name)?.hidden ?? false;
    if (!isBuiltin(component) || isEntry(component)) return false;
    if (isContent(component)) return isHiddenByConditions(component, submitted);
    if (isLayout(component)) {
        if (isHiddenByConditions(component, submitted)) return true;
        const children = shownComponents(component.children, operation);
        return component.children.length > 0 && children.every((child) => isHidden(child, context));
    }
    if (component.component === 'Hidden') return true;
    return states.get(component.name)?.hidden ?? false;
}

/** The headings of the sections that show, in the form's order, inside layouts or not. */
function sectionHeadings(components: AnyComponent[], context: Context): string[] {
    return shownComponents(components, context.store.operation).flatMap((component) => {
        if (!isBuiltin(component) || !isLayout(component) || isHidden(component, context)) return [];
        const inner = sectionHeadings(component.children, context);
        return component.component === 'Section' ? [component.heading, ...inner] : inner;
    });
}

/** How many items the relationship field that a tab's `badgeCount` names holds now, as the user picks them. */
function badgeCount(tab: Tab, context: Context) {
    if (!tab.badgeCount) return undefined;
    const value = context.store.values[tab.badgeCount];
    return Array.isArray(value) ? value.length : 0;
}

/** The field as a group around it shows it: fused fields keep their labels for screen readers alone. */
function inGroup<C extends FormField>(component: C, context: Context): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

type BuiltinFieldProps = {
    component: Exclude<FieldComponent, { component: 'Hidden' }>;
    state: FieldState;
    context: Context;
};

/** A built-in field, which holds its place with its label while its control's chunk loads. */
function BuiltinField(props: BuiltinFieldProps) {
    const { component, context } = props;
    const id = (context.idPrefix ?? '') + component.name;
    const editor =
        context.store.operation !== 'view' &&
        (component.component === 'RichEditor' ||
            component.component === 'MarkdownEditor' ||
            component.component === 'CodeEditor');
    return (
        <Suspense
            fallback={
                editor ? (
                    <EditorPlaceholder component={component} id={id} />
                ) : (
                    <FieldPlaceholder component={component} id={id} />
                )
            }
        >
            <Control {...props} />
        </Suspense>
    );
}

function Control({ component, state, context }: BuiltinFieldProps) {
    const { store, resourceUrl, optionLabels, recordKey, files } = context;
    const { name } = component;
    const path = (context.fieldPath ?? '') + name;
    const optionLabel = chosenOptionLabel(optionLabels[path], store.values[name], context.fieldPath !== undefined);
    const live = useLiveField(store, component);
    // A View page without an infolist shows each field's value as an entry would, with no control.
    if (store.operation === 'view' && isPresented(component)) {
        return <FieldValue component={component} value={store.values[name]} optionLabel={optionLabel} />;
    }
    // A text input shows a read-only value as it is, and any other control, which has no read-only state, disabled.
    const props = controlProps(component, state, context, !showsReadOnly(component), live);
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} {...props} />;
        case 'Textarea':
            return <textarea.TextareaField component={component} {...props} />;
        case 'Select': {
            // Options that a live field's hook set replace the select's own, including those it would search or load.
            const options = store.patches[name]?.options;
            // In a list's items, what the other items chose may be shown but not chosen.
            const taken =
                component.disableOptionsWhenSelectedInSiblingRepeaterItems && context.siblings
                    ? siblingChoices(
                          context.siblings.map((sibling) => sibling[name]),
                          store.values[name],
                      )
                    : [];
            const disabledOptions = [...(component.disabledOptions ?? []), ...taken];
            return (
                <SelectField
                    component={
                        options
                            ? {
                                  ...component,
                                  options,
                                  optionGroups: [],
                                  relationship: null,
                                  optionsFrom: null,
                                  disabledOptions,
                              }
                            : { ...component, disabledOptions }
                    }
                    {...props}
                    path={path}
                    optionsUrl={resourceUrl}
                    optionLabel={optionLabel}
                    parentValue={
                        typeof component.optionsFrom === 'string'
                            ? store.values[component.optionsFrom]
                            : component.optionsFrom?.map((parent) => store.values[parent])
                    }
                    recordKey={recordKey}
                />
            );
        }
        case 'TreeSelect':
            return (
                <TreeSelectField
                    component={component}
                    {...props}
                    optionsUrl={resourceUrl}
                    optionLabel={typeof optionLabels[name] === 'string' ? optionLabels[name] : undefined}
                    recordKey={recordKey}
                />
            );
        case 'Toggle':
            return <toggle.ToggleField component={component} {...props} />;
        case 'DateTimePicker':
            return <DateTimePickerField component={component} {...props} />;
        case 'Checkbox':
            return <checkbox.CheckboxField component={component} {...props} />;
        case 'CheckboxList':
            return <CheckboxListField component={component} {...props} optionsUrl={resourceUrl} />;
        case 'Radio':
            return <RadioField component={component} {...props} />;
        case 'ToggleButtons':
            return <ToggleButtonsField component={component} {...props} />;
        case 'TagsInput':
            return <TagsInputField component={component} {...props} />;
        case 'KeyValue':
            return <KeyValueField component={component} {...props} />;
        case 'ColorPicker':
            return <ColorPickerField component={component} {...props} />;
        case 'OneTimeCodeInput':
            return <OneTimeCodeInputField component={component} {...props} />;
        case 'TimePicker':
            return <TimePickerField component={component} {...props} />;
        case 'Slider':
            return <SliderField component={component} {...props} />;
        case 'CodeEditor':
            return <CodeEditorField component={component} {...props} />;
        case 'FileUpload':
            return (
                <FileUploadField
                    component={component}
                    {...props}
                    target={files?.target}
                    path={path}
                    urls={files?.urls?.[path]}
                    names={component.fileNamesField ? store.values[component.fileNamesField] : undefined}
                    trackUpload={store.trackUpload}
                />
            );
        case 'RichEditor':
            return (
                <RichEditorField
                    component={component}
                    {...props}
                    target={files?.target}
                    path={path}
                    urls={files?.urls?.[path]}
                    trackUpload={store.trackUpload}
                    resourceUrl={resourceUrl}
                />
            );
        case 'MarkdownEditor':
            return (
                <MarkdownEditorField
                    component={component}
                    {...props}
                    target={files?.target}
                    path={path}
                    trackUpload={store.trackUpload}
                />
            );
        case 'Repeater': {
            // A table's cell holds one of the item's components, across the whole cell.
            const columns = grid.gridColumns(component.table?.length ? {} : component.columns);
            return (
                <RepeaterField
                    component={component}
                    {...props}
                    store={store}
                    renderItem={(item, idPrefix, siblings, components = component.children) => (
                        <grid.GridLayout columns={columns}>
                            <Items
                                components={components}
                                columns={columns}
                                fallback={1}
                                context={{
                                    ...context,
                                    store: item,
                                    idPrefix,
                                    fieldPath: `${path}.`,
                                    siblings,
                                    nested: true,
                                    fused: false,
                                }}
                            />
                        </grid.GridLayout>
                    )}
                />
            );
        }
        case 'Builder':
            return (
                <BuilderField
                    component={component}
                    {...props}
                    store={store}
                    renderBlock={(block, item, idPrefix, siblings) => {
                        const columns = grid.gridColumns(block.columns);
                        return (
                            <grid.GridLayout columns={columns}>
                                <Items
                                    components={block.children}
                                    columns={columns}
                                    fallback={1}
                                    context={{
                                        ...context,
                                        store: item,
                                        idPrefix,
                                        fieldPath: `${path}.${block.name}.`,
                                        siblings,
                                        nested: true,
                                        fused: false,
                                    }}
                                />
                            </grid.GridLayout>
                        );
                    }}
                />
            );
        default:
            return unreachable(component);
    }
}

/**
 * A host's field: the control that its asset module registers, with the props of a built-in's, inside the field's
 * label, helper text and error. A control has no read-only state of its own, so a read-only field shows it disabled.
 */
function HostField({ component, state, context }: { component: CustomField; state: FieldState; context: Context }) {
    const live = useLiveField(context.store, component);
    const props: CustomFieldProps = { component, ...controlProps(component, state, context, true, live) };
    return (
        <Field data-invalid={!!props.error}>
            <FieldHeading component={component} id={props.id} />
            <HostComponent name={component.component} props={props} fallback={<ControlPlaceholder />} />
            <FieldHelperText component={component} id={props.id} value={props.value} />
            <FieldError id={errorId(props.id)}>{props.error}</FieldError>
        </Field>
    );
}

/**
 * What a field's control renders with, but its schema: its value in the store and the `live` `onChange` and `onBlur`
 * that write it, its id, the ids that describe it, its error, and whether it is disabled, which a read-only field is
 * too when its control `disablesReadOnly`.
 */
function controlProps(
    component: FormField,
    state: FieldState,
    context: Context,
    disablesReadOnly: boolean,
    live: ReturnType<typeof useLiveField>,
) {
    const { store } = context;
    const { name } = component;
    const error = store.errors[name];
    const id = (context.idPrefix ?? '') + name;
    return {
        value: store.values[name],
        onChange: live.onChange,
        onBlur: live.onBlur,
        id,
        ariaDescribedBy:
            [hasHelperText(component) && descriptionId(id), hasHint(component) && hintId(id), error && errorId(id)]
                .filter(Boolean)
                .join(' ') || undefined,
        error,
        // The View page shows the form read-only.
        disabled:
            store.operation === 'view' ||
            state.hidden ||
            state.disabled ||
            isDisabled(component, store.operation) ||
            (!!component.readOnly && disablesReadOnly),
    };
}

/** Whether the conditions of a layout or a callout hide it over the values that the form submits. */
function isHiddenByConditions(component: LayoutComponent | ContentComponent, values: FormStore['submitted']) {
    return 'visibleWhen' in component || 'hiddenWhen' in component ? fieldState(component, values).hidden : false;
}

/**
 * Once its grid is `sm` wide, the classes that put a field's label beside its control when the field or a layout
 * around it asks to: the field's heading takes the first of three columns, and its control, helper text and error the
 * other two, under one another. A popup that renders in place keeps out of the grid. The control's rule leaves the
 * heading out, as the two rules weigh the same and the later would move it.
 */
function inlineLabel(component: FormField, context: Context) {
    if (!component.inlineLabel && !context.inlineLabel) return undefined;
    return cn(
        '@sm:[&>[role=group]]:grid @sm:[&>[role=group]]:grid-cols-3 @sm:[&>[role=group]]:items-start @sm:[&>[role=group]]:gap-x-4',
        '@sm:[&>[role=group]>:not([popover],:first-child)]:col-span-2 @sm:[&>[role=group]>:not([popover],:first-child)]:col-start-2',
        '@sm:[&>[role=group]>:first-child]:col-span-1 @sm:[&>[role=group]>:first-child]:col-start-1 @sm:[&>[role=group]>:first-child]:row-start-1 @sm:[&>[role=group]>:first-child]:pt-2',
    );
}

/** Whether the field's control shows a read-only value itself, as a text input does. */
function showsReadOnly(component: FieldComponent) {
    switch (component.component) {
        case 'TextInput':
        case 'Textarea':
        case 'DateTimePicker':
        case 'TimePicker':
        case 'ColorPicker':
        case 'OneTimeCodeInput':
        case 'TagsInput':
        case 'KeyValue':
        case 'FileUpload':
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
        case 'Slider':
            return true;
        default:
            return false;
    }
}

/**
 * Focuses the control of the field `name` when the page opens: on a full load, and after a visit to the page, which
 * otherwise focuses the page's heading.
 */
function useAutofocus(name: string | undefined) {
    useEffect(() => {
        if (!name) return;
        const focus = () => document.getElementById(name)?.focus({ preventScroll: true });
        focus();
        return router.on('navigate', focus);
    }, [name]);
}

/** The built-in as `operation`'s page shows it: `required` there when `requiredOn` names the page or `requiredWhen` holds. */
function onPage<C extends FormField>(component: C, operation: Operation, requiredWhen: boolean): C {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
}

/** Holds a control's place while its chunk loads, as tall as a text input. */
function ControlPlaceholder() {
    return (
        <div
            aria-hidden="true"
            className="h-(--control-h) animate-pulse rounded-lg border border-input bg-muted/40 motion-reduce:animate-none"
        />
    );
}

/** Holds a built-in field's place while its control's chunk loads: its label, and a control's box. */
function FieldPlaceholder({ component, id }: { component: FieldBase; id: string }) {
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            <ControlPlaceholder />
        </Field>
    );
}

/** Holds the place of tabs or a wizard while its chunk loads: the row of its tabs or steps, and a box below. */
function LayoutPlaceholder() {
    return (
        <div aria-hidden="true" className="flex flex-col gap-4">
            <Skeleton className="h-(--control-h)" />
            <Skeleton className="min-h-40" />
        </div>
    );
}

/**
 * Holds an editor's place while its chunk loads: the field's label, and a box as tall as the editor starts, with its
 * toolbar's row, which tells assistive technology that the editor is loading.
 */
function EditorPlaceholder({ component, id }: { component: FieldBase; id: string }) {
    const t = useTranslator();
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            <div
                role="status"
                className="flex animate-pulse flex-col overflow-hidden rounded-lg border border-input bg-muted/40"
            >
                <div className="h-9 border-b border-input" />
                <div className="min-h-40" />
                <span className="sr-only">{t('forms.fields.editor.loading', { label: component.label })}</span>
            </div>
        </Field>
    );
}

function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}
