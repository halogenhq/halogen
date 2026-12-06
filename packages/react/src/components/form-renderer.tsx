import {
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
    shownComponents,
    shownFields,
    type AnyComponent,
    type Breakpoints,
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
    type FormField,
    type FormStore,
    type LayoutComponent,
    type Operation,
    type OptionLabels,
    type Step,
    type Tab,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cn } from 'cn';
import { lazy, Suspense, useEffect, useRef } from 'react';
import { EntryView } from '@/components/entries/entry';
import * as builder from '@/components/fields/builder';
import * as checkbox from '@/components/fields/checkbox';
import * as checkboxList from '@/components/fields/checkbox-list';
import * as colorPicker from '@/components/fields/color-picker';
import * as dateRangePicker from '@/components/fields/date-range-picker';
import * as dateTimePicker from '@/components/fields/date-time-picker';
import { FieldHeading, FieldHelperText, hasHelperText, hasHint } from '@/components/fields/field-label';
import { ActionsRow, FormActionsProvider } from '@/components/fields/form-actions';
import * as fileUpload from '@/components/fields/file-upload';
import * as grid from '@/components/fields/grid';
import * as keyValue from '@/components/fields/key-value';
import * as radio from '@/components/fields/radio';
import * as repeater from '@/components/fields/repeater';
import * as section from '@/components/fields/section';
import * as select from '@/components/fields/select';
import * as slider from '@/components/fields/slider';
import * as tagsInput from '@/components/fields/tags-input';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as timePicker from '@/components/fields/time-picker';
import * as toggle from '@/components/fields/toggle';
import * as toggleButtons from '@/components/fields/toggle-buttons';
import { HostComponent, UnknownComponent } from '@/components/host-component';
import * as callout from '@/components/layouts/callout';
import * as fieldset from '@/components/layouts/fieldset';
import * as tabs from '@/components/layouts/tabs';
import * as wizard from '@/components/layouts/wizard';
import { Field, FieldError } from '@/components/ui/field';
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
    /** The form's `columns`, two from the `sm` breakpoint up unless set. */
    columns?: Breakpoints<number>;
    /** The route key of the record being edited, which a relationship select that ignores it leaves out. */
    recordKey?: string;
    /**
     * The resource whose form uploads files through its file fields, by slug, and the URLs of the files the record
     * holds. A form without it, such as an action's, can't upload.
     */
    files?: { resource: string; urls?: FileUrls };
};

/** What every component of the form renders with, inside layouts or not: its columns at each breakpoint. */
type Context = Required<Omit<Props, 'columns' | 'recordKey' | 'files'>> & {
    columns: grid.Responsive<number>;
    recordKey?: string;
    files?: Props['files'];
    /** What the ids of the controls start with: a repeater item's path, such as `members.0.`. */
    idPrefix?: string;
    /** Whether a layout around the components puts their fields' labels beside their inputs. */
    inlineLabel?: boolean;
};

const formColumns: Breakpoints<number> = { sm: 2 };

const settled: FieldState = { hidden: false, required: false, disabled: false };

// Loaded on first use, since TipTap and ProseMirror bring their weight to its chunk.
const RichEditorField = lazy(() =>
    import('@/components/fields/rich-editor').then((module) => ({ default: module.RichEditorField })),
);
// Loaded on first use, with marked and DOMPurify for its preview.
const MarkdownEditorField = lazy(() =>
    import('@/components/fields/markdown-editor').then((module) => ({ default: module.MarkdownEditorField })),
);
// Loaded on first use, with CodeMirror.
const CodeEditorField = lazy(() =>
    import('@/components/fields/code-editor').then((module) => ({ default: module.CodeEditorField })),
);

/**
 * Renders the store's form. Each field shows its value in the store and writes it back, and the store evaluates the
 * fields' `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen` as the user edits it, without a request. A
 * conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
 * validate it. Layouts nest components in their `children`, whose fields the form submits as its own. Entries show
 * the record's value under their name, and submit nothing. The host's fields and entries render the components that its
 * asset modules register. The first field with `autofocus` takes the focus when the page opens, and a submit that fails
 * validation focuses the first invalid field. A live field sends the form's state to the server as it changes, and
 * shows what its `after_state_updated` answers: the values it set, and the options of a select it replaced. A field's
 * actions and a row of actions run on the store's state (see `FormStore.runAction`).
 */
export function FormRenderer({
    store,
    resourceUrl,
    optionLabels = {},
    entryUrls = {},
    columns = formColumns,
    recordKey,
    files,
}: Props) {
    const context = {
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
    return (
        <FormActionsProvider value={store}>
            <grid.GridLayout ref={root} columns={context.columns} data-halogen-form="">
                <Items components={store.components} columns={context.columns} fallback="full" context={context} />
            </grid.GridLayout>
        </FormActionsProvider>
    );
}

/**
 * The components of a grid of `columns` columns at each breakpoint. Each spans its `columnSpan`, or else `fallback`,
 * from its `columnStart`.
 */
function Items({
    components,
    columns,
    fallback,
    context,
}: {
    components: AnyComponent[];
    columns: grid.Responsive<number>;
    fallback: ColumnSpan;
    context: Context;
}) {
    const { operation, states } = context.store;
    return shownComponents(components, operation).map((component, index) => {
        if (isCustomField(component)) {
            const state = states.get(component.name) ?? settled;
            const span = grid.gridItem(columns, component, fallback);
            return (
                <div
                    key={component.name}
                    hidden={state.hidden}
                    className={cn('min-w-0', inlineLabel(component, context), span.className)}
                    style={span.style}
                >
                    <HostField
                        component={onPage(component, operation, state.required)}
                        state={state}
                        context={context}
                    />
                </div>
            );
        }
        if (isCustomEntry(component)) {
            const span = grid.gridItem(columns, component, fallback);
            return (
                <div key={`entry-${component.name}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <EntryView
                        component={component}
                        value={context.store.record?.[component.name]}
                        url={context.entryUrls[component.name]}
                    />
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
        const span = grid.gridItem(columns, placement(component), fallback);
        // A layout or a callout that its conditions hide stays mounted, as its fields, which carry the conditions too.
        if (isLayout(component)) {
            return (
                <div
                    key={`layout-${index}`}
                    hidden={isHiddenByConditions(component, context.store.submitted)}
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
                    {component.component === 'Callout' ? (
                        <callout.CalloutView component={component} />
                    ) : (
                        <ActionsRow component={component} />
                    )}
                </div>
            );
        }
        if (isEntry(component)) {
            return (
                <div key={`entry-${component.name}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <EntryView
                        component={component}
                        value={context.store.record?.[component.name]}
                        url={context.entryUrls[component.name]}
                    />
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
                    component={onPage(component, operation, state.required)}
                    state={state}
                    context={context}
                />
            </div>
        );
    });
}

/**
 * A section's, a tab's and a wizard step's components are laid out in the form's columns, and those of a grid, a group
 * or a fieldset in its own, taking one column each by default. A group has no chrome.
 */
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    const { operation, errors } = context.store;
    const formColumns = (children: AnyComponent[]) => (
        <grid.GridLayout columns={context.columns}>
            <Items components={children} columns={context.columns} fallback="full" context={context} />
        </grid.GridLayout>
    );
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
                >
                    {formColumns(component.children)}
                </section.SectionLayout>
            );
        }
        case 'Grid':
        case 'Group': {
            const columns = grid.gridColumns(component.columns ?? {});
            return (
                <grid.GridLayout columns={columns}>
                    <Items components={component.children} columns={columns} fallback={1} context={context} />
                </grid.GridLayout>
            );
        }
        case 'Fieldset': {
            const columns = grid.gridColumns(component.columns);
            return (
                <fieldset.FieldsetLayout component={component}>
                    <grid.GridLayout columns={columns}>
                        <Items components={component.children} columns={columns} fallback={1} context={context} />
                    </grid.GridLayout>
                </fieldset.FieldsetLayout>
            );
        }
        case 'Tabs':
            return (
                <tabs.TabsLayout
                    component={component}
                    tabs={component.children
                        .filter((child): child is BuiltinComponent & Tab => child.component === 'Tab')
                        .map((tab) => ({ tab, errors: invalidFields(tab.children) }))}
                    renderTab={(tab) => formColumns(tab.children)}
                />
            );
        case 'Wizard':
            return (
                <wizard.WizardLayout
                    steps={component.children
                        .filter((child): child is BuiltinComponent & Step => child.component === 'Step')
                        .map((step) => ({
                            step,
                            fields: shownFields(step.children, operation).map(({ name }) => name),
                            errors: invalidFields(step.children),
                        }))}
                    renderStep={(step) => formColumns(step.children)}
                    validate={context.store.validate}
                    validating={context.store.validating}
                    processing={context.store.processing}
                />
            );
        case 'DateRangePicker':
            return <RangeField component={component} context={context} />;
        // Only tabs and a wizard hold a tab and a step, so one anywhere else shows its components as they are.
        case 'Tab':
        case 'Step':
            return formColumns(component.children);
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
    return <dateRangePicker.DateRangePickerField component={component} start={startEnd} end={endEnd} />;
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

function BuiltinField({
    component,
    state,
    context,
}: {
    component: Exclude<FieldComponent, { component: 'Hidden' }>;
    state: FieldState;
    context: Context;
}) {
    const { store, resourceUrl, optionLabels, recordKey, files } = context;
    const { name } = component;
    const live = useLiveField(store, component);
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
            return (
                <select.SelectField
                    component={
                        options
                            ? { ...component, options, optionGroups: [], relationship: null, optionsFrom: null }
                            : component
                    }
                    {...props}
                    optionsUrl={resourceUrl}
                    optionLabel={optionLabels[name]}
                    parentValue={
                        typeof component.optionsFrom === 'string'
                            ? store.values[component.optionsFrom]
                            : component.optionsFrom?.map((parent) => store.values[parent])
                    }
                    recordKey={recordKey}
                />
            );
        }
        case 'Toggle':
            return <toggle.ToggleField component={component} {...props} />;
        case 'DateTimePicker':
            return <dateTimePicker.DateTimePickerField component={component} {...props} />;
        case 'Checkbox':
            return <checkbox.CheckboxField component={component} {...props} />;
        case 'CheckboxList':
            return <checkboxList.CheckboxListField component={component} {...props} optionsUrl={resourceUrl} />;
        case 'Radio':
            return <radio.RadioField component={component} {...props} />;
        case 'ToggleButtons':
            return <toggleButtons.ToggleButtonsField component={component} {...props} />;
        case 'TagsInput':
            return <tagsInput.TagsInputField component={component} {...props} />;
        case 'KeyValue':
            return <keyValue.KeyValueField component={component} {...props} />;
        case 'ColorPicker':
            return <colorPicker.ColorPickerField component={component} {...props} />;
        case 'TimePicker':
            return <timePicker.TimePickerField component={component} {...props} />;
        case 'Slider':
            return <slider.SliderField component={component} {...props} />;
        case 'CodeEditor':
            return (
                <Suspense fallback={<EditorPlaceholder component={component} id={props.id} />}>
                    <CodeEditorField component={component} {...props} />
                </Suspense>
            );
        case 'FileUpload':
            return (
                <fileUpload.FileUploadField
                    component={component}
                    {...props}
                    resource={files?.resource}
                    record={recordKey}
                    urls={files?.urls?.[name]}
                    trackUpload={store.trackUpload}
                />
            );
        case 'RichEditor':
            return (
                <Suspense fallback={<EditorPlaceholder component={component} id={props.id} />}>
                    <RichEditorField
                        component={component}
                        {...props}
                        resource={files?.resource}
                        record={recordKey}
                        urls={files?.urls?.[name]}
                        trackUpload={store.trackUpload}
                    />
                </Suspense>
            );
        case 'MarkdownEditor':
            return (
                <Suspense fallback={<EditorPlaceholder component={component} id={props.id} />}>
                    <MarkdownEditorField component={component} {...props} />
                </Suspense>
            );
        case 'Repeater': {
            const columns = grid.gridColumns(component.columns);
            return (
                <repeater.RepeaterField
                    component={component}
                    {...props}
                    store={store}
                    renderItem={(item, idPrefix) => (
                        <grid.GridLayout columns={columns}>
                            <Items
                                components={component.children}
                                columns={columns}
                                fallback={1}
                                context={{ ...context, store: item, idPrefix }}
                            />
                        </grid.GridLayout>
                    )}
                />
            );
        }
        case 'Builder':
            return (
                <builder.BuilderField
                    component={component}
                    {...props}
                    store={store}
                    renderBlock={(block, item, idPrefix) => {
                        const columns = grid.gridColumns(block.columns);
                        return (
                            <grid.GridLayout columns={columns}>
                                <Items
                                    components={block.children}
                                    columns={columns}
                                    fallback={1}
                                    context={{ ...context, store: item, idPrefix }}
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
 * From the `sm` breakpoint up, the classes that put a field's label beside its control when the field or a layout
 * around it asks to: the field's heading takes the first of three columns, and its control, helper text and error the
 * other two, under one another. A popup that renders in place keeps out of the grid.
 */
function inlineLabel(component: FormField, context: Context) {
    if (!component.inlineLabel && !context.inlineLabel) return undefined;
    return cn(
        'sm:[&>[role=group]]:grid sm:[&>[role=group]]:grid-cols-3 sm:[&>[role=group]]:items-start sm:[&>[role=group]]:gap-x-4',
        'sm:[&>[role=group]>:not([popover])]:col-span-2 sm:[&>[role=group]>:not([popover])]:col-start-2',
        'sm:[&>[role=group]>:first-child]:col-span-1 sm:[&>[role=group]>:first-child]:col-start-1 sm:[&>[role=group]>:first-child]:row-start-1 sm:[&>[role=group]>:first-child]:pt-2',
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

/** Holds a host's control's place while its chunk loads. */
function ControlPlaceholder() {
    return <div aria-hidden="true" className="h-9 animate-pulse rounded-md border border-input-border bg-muted/40" />;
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
                className="flex animate-pulse flex-col overflow-hidden rounded-lg border border-input-border bg-muted/40"
            >
                <div className="h-9 border-b border-input-border" />
                <div className="min-h-40" />
                <span className="sr-only">{t('forms.fields.editor.loading', { label: component.label })}</span>
            </div>
        </Field>
    );
}

function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}
