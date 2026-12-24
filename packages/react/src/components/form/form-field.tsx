import {
    changeField,
    chosenOptionLabel,
    descriptionId,
    errorId,
    fieldOptions,
    hintId,
    isBuiltin,
    isDisabled,
    isPresented,
    leaveField,
    siblingChoices,
    unreachable,
    type Component,
    type BuiltinComponent,
    type CustomField,
    type CustomFieldProps,
    type DateRangePicker,
    type DateTimePicker,
    type FieldBase,
    type FieldComponent,
    type FieldSnapshot,
    type FieldState,
    type FileDetailsByPath,
    type FileUrls,
    type FormField,
    type FormStore,
    type Operation,
    type OptionLabel,
    type OptionLabels,
    type SelectOption,
    type UploadTarget,
} from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import { fieldUpload } from '@halogenhq/core/upload';
import type { FormDataConvertible } from '@inertiajs/core';
import { useMemo, type CSSProperties, type ReactNode } from 'react';
import { BrowserSuspense, Suspense } from '@/components/suspense';
import * as checkbox from '@/components/fields/checkbox';
import { FieldHeading, FieldHelperText, hasHelperText, hasHint, useLabelInside } from '@/components/fields/field-label';
import * as textInput from '@/components/fields/text-input';
import * as toggle from '@/components/fields/toggle';
import { chunks, valueChunk } from '@/components/form/form-chunks';
import { ControlPlaceholder, LabelledPlaceholder, RangeFieldPlaceholder } from '@/components/form/field-placeholder';
import { HostComponent } from '@/components/host-component';
import { Field, FieldError } from '@/components/ui/field';
import { useFormField, useFormSelector } from '@/hooks/use-form-store';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { lazyExport } from '@/lib/lazy';

// `target` is what the file fields upload for: a resource's form or a schema page's, or an action's modal. `urls` show
// the record's files, `downloadUrls` download them and `details` say what the viewer shows of them, by field path.
export type FormFiles = {
    target: UploadTarget;
    urls?: FileUrls;
    downloadUrls?: FileUrls;
    details?: FileDetailsByPath;
    // Whom the form is about, whose initials an empty avatar shows.
    person?: string;
};

// The same object for as long as the form draws the same things, so that only what follows a value draws again with it.
export type FormContext = {
    store: FormStore;
    // A block's preview shows its values as a View page does.
    operation: Operation;
    // The rich editor loads its mentions and blocks under it.
    resourceUrl: string;
    // The selects and the host's fields whose options the server finds ask for them under it.
    optionsUrl: string;
    // The records that the relationship fields have chosen, by field.
    optionLabels: OptionLabels;
    // By the entry's name.
    entryUrls: Record<string, string>;
    columns: PerSize<number>;
    // A relationship select that ignores the record being edited leaves it out.
    recordKey?: string;
    files?: FormFiles;
    // Starts the ids of the controls: a repeater item's path, such as `members.0.`.
    idPrefix?: string;
    // Starts the fields' paths in the form's schema, which their uploads, option searches and option labels name them
    // by: a repeater's items', such as `speakers.`, or a builder's blocks' of one type, as `sections.sponsor.`, which
    // every item shares.
    fieldPath?: string;
    // A layout around the components puts their fields' labels beside their inputs.
    inlineLabel?: boolean;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Each label of fields fused into one control is for screen readers alone.
    fused?: boolean;
    labelLinks?: Record<string, ReactNode>;
    // In a grid of their own `columns`, one column each.
    renderItems: (components: Component[], columns: PerSize<number>, context: FormContext) => ReactNode;
};

const TextareaField = lazyExport(chunks.Textarea, 'TextareaField');
const SelectField = lazyExport(chunks.Select, 'SelectField');
const TreeSelectField = lazyExport(chunks.TreeSelect, 'TreeSelectField');
const DateTimePickerField = lazyExport(chunks.DateTimePicker, 'DateTimePickerField');
const SharedZoneField = lazyExport(chunks.DateTimePicker, 'SharedZoneField');
const DateRangePickerField = lazyExport(chunks.DateRangePicker, 'DateRangePickerField');
const TimePickerField = lazyExport(chunks.TimePicker, 'TimePickerField');
const CheckboxListField = lazyExport(chunks.CheckboxList, 'CheckboxListField');
const RadioField = lazyExport(chunks.Radio, 'RadioField');
const ToggleButtonsField = lazyExport(chunks.ToggleButtons, 'ToggleButtonsField');
const TagsInputField = lazyExport(chunks.TagsInput, 'TagsInputField');
const KeyValueField = lazyExport(chunks.KeyValue, 'KeyValueField');
const ColorPickerField = lazyExport(chunks.ColorPicker, 'ColorPickerField');
const IconPickerField = lazyExport(chunks.IconPicker, 'IconPickerField');
const PhoneInputField = lazyExport(chunks.PhoneInput, 'PhoneInputField');
const OneTimeCodeInputField = lazyExport(chunks.OneTimeCodeInput, 'OneTimeCodeInputField');
const SliderField = lazyExport(chunks.Slider, 'SliderField');
const FileUploadField = lazyExport(chunks.FileUpload, 'FileUploadField');
const RepeaterField = lazyExport(chunks.Repeater, 'RepeaterField');
const BuilderField = lazyExport(chunks.Builder, 'BuilderField');
const RichEditorField = lazyExport(chunks.RichEditor, 'RichEditorField');
const MarkdownEditorField = lazyExport(chunks.MarkdownEditor, 'MarkdownEditorField');
const CodeEditorField = lazyExport(chunks.CodeEditor, 'CodeEditorField');
const FieldValue = lazyExport(valueChunk, 'FieldValue');

// Each end is a field of the store, which writes its own column and shows its own error.
export function RangeField({ component, context }: { component: DateRangePicker; context: FormContext }) {
    const [start, end] = component.children.filter(
        (child): child is PickerComponent => isBuiltin(child) && child.component === 'DateTimePicker',
    );
    const startEnd = useRangeEnd(start, context);
    const endEnd = useRangeEnd(end, context);
    return (
        <Suspense fallback={<RangeFieldPlaceholder component={component} />}>
            <DateRangePickerField component={component} start={startEnd} end={endEnd} />
        </Suspense>
    );
}

// The one zone of several date and time inputs, which hides once all of them do.
export function ZoneItem({
    id,
    inputs,
    context: { store },
    className,
    style,
}: {
    id: string;
    inputs: DateTimePicker[];
    context: FormContext;
    className?: string;
    style?: CSSProperties;
}) {
    const values = useFormSelector(store, (form) => inputs.map(({ name }) => form.values[name]));
    const hidden = useFormSelector(store, () => inputs.every(({ name }) => store.getField(name).state.hidden));
    return (
        <div hidden={hidden} className={className} style={style}>
            <Suspense fallback={null}>
                <SharedZoneField id={id} inputs={inputs} values={values} />
            </Suspense>
        </div>
    );
}

type PickerComponent = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

function useRangeEnd(component: PickerComponent, context: FormContext) {
    const field = useFormField(context.store, component.name);
    const shown = onPage(component, context.operation, field.state.required);
    return { component: shown, ...controlProps(shown, field, context, false) };
}

// Fused fields keep their labels for screen readers alone.
export function inGroup<C extends FormField>(component: C, context: FormContext): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

export type ListComponent = Extract<FieldComponent, { component: 'Repeater' | 'Builder' }>;

type BuiltinFieldProps = {
    component: Exclude<FieldComponent, ListComponent | { component: 'Hidden' }>;
    field: FieldSnapshot;
    context: FormContext;
};

// Holds its place with its label while its control's chunk loads.
export function BuiltinField(props: BuiltinFieldProps) {
    const { component, context } = props;
    const id = (context.idPrefix ?? '') + component.name;
    const editor =
        context.operation !== 'view' &&
        (component.component === 'RichEditor' ||
            component.component === 'MarkdownEditor' ||
            component.component === 'CodeEditor');
    const Boundary = editor ? BrowserSuspense : Suspense;
    return (
        <Boundary
            fallback={
                editor ? (
                    <EditorPlaceholder component={component} id={id} />
                ) : (
                    <FieldPlaceholder component={component} id={id} />
                )
            }
        >
            <Control {...props} />
        </Boundary>
    );
}

// Each item follows its own values, so the list draws again only as its items come, go or move.
export function ListField({
    component,
    state,
    error,
    context,
}: {
    component: ListComponent;
    state: FieldState;
    error?: string;
    context: FormContext;
}) {
    const id = (context.idPrefix ?? '') + component.name;
    const props = { context, id, error, disabled: isControlDisabled(component, state, context.operation, true) };
    return (
        <Suspense fallback={<FieldPlaceholder component={component} id={id} />}>
            {component.component === 'Repeater' ? (
                <RepeaterField component={component} {...props} />
            ) : (
                <BuilderField component={component} {...props} />
            )}
        </Suspense>
    );
}

function Control({ component, field, context }: BuiltinFieldProps) {
    const { store, operation, resourceUrl, optionsUrl, optionLabels, recordKey, files } = context;
    const { name } = component;
    const path = (context.fieldPath ?? '') + name;
    // The type of a polymorphic relation that the item holds, which names its record among the items' labels.
    const from =
        component.component === 'Select' && typeof component.optionsFrom === 'string' ? component.optionsFrom : null;
    const parent = useFormSelector(store, (form) => (from === null ? undefined : form.values[from]));
    const optionLabel = chosenOptionLabel(optionLabels[path], field.value, context.fieldPath !== undefined, parent);
    // A View page without an infolist shows each field's value as an entry would, with no control.
    if (operation === 'view' && isPresented(component)) {
        return (
            <FieldValue component={component} value={field.value} optionLabel={optionLabel} resourceUrl={resourceUrl} />
        );
    }
    // A control with a read-only state shows the value as it is, and any other control disabled.
    const props = controlProps(component, field, context, !showsReadOnly(component));
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} {...props} />;
        case 'Textarea':
            return <TextareaField component={component} {...props} />;
        case 'Select':
            return (
                <SelectControl
                    component={component}
                    props={props}
                    patched={field.patch?.options}
                    path={path}
                    optionLabel={optionLabel}
                    context={context}
                />
            );
        case 'TreeSelect':
            return (
                <TreeSelectField
                    component={component}
                    {...props}
                    optionsUrl={optionsUrl}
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
            return <CheckboxListField component={component} {...props} optionsUrl={optionsUrl} recordKey={recordKey} />;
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
        case 'IconPicker':
            return <IconPickerField component={component} {...props} optionsUrl={optionsUrl} path={path} />;
        case 'PhoneInput':
            return <PhoneInputField component={component} {...props} />;
        case 'OneTimeCodeInput':
            return <OneTimeCodeInputField component={component} {...props} />;
        case 'TimePicker':
            return <TimePickerField component={component} {...props} />;
        case 'Slider':
            return <SliderField component={component} {...props} />;
        case 'CodeEditor':
            return <CodeEditorField component={component} {...props} />;
        case 'FileUpload':
            return <FileUploadControl component={component} props={props} path={path} context={context} />;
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
        default:
            return unreachable(component);
    }
}

type ControlProps = ReturnType<typeof controlProps>;

// Options that a live field's hook set, `patched`, replace the select's own, including those it would search or load.
// What the other items of its list chose may be shown but not chosen.
function SelectControl({
    component,
    props,
    patched,
    path,
    optionLabel,
    context,
}: {
    component: Extract<FieldComponent, { component: 'Select' }>;
    props: ControlProps;
    patched?: SelectOption[];
    path: string;
    optionLabel?: OptionLabel;
    context: FormContext;
}) {
    const { store, optionsUrl, recordKey } = context;
    const { name, optionsFrom, distinctSiblingOptions } = component;
    const parents = useFormSelector(store, (form) =>
        (typeof optionsFrom === 'string' ? [optionsFrom] : (optionsFrom ?? [])).map((parent) => form.values[parent]),
    );
    const first = typeof optionsFrom === 'string' ? optionsFrom : optionsFrom?.[0];
    const parentLabel = useFormSelector(store, (form) =>
        first === undefined ? undefined : form.fields.find((field) => field.name === first)?.label,
    );
    const taken = useFormSelector(store, (form) =>
        distinctSiblingOptions
            ? siblingChoices(
                  form.siblings.map((sibling) => sibling[name]),
                  form.values[name],
              )
            : [],
    );
    const disabledOptions = [...(component.disabledOptions ?? []), ...taken];
    return (
        <SelectField
            component={
                patched
                    ? {
                          ...component,
                          options: patched,
                          optionGroups: [],
                          relationship: undefined,
                          optionsFrom: undefined,
                          optionsSource: undefined,
                          disabledOptions,
                      }
                    : { ...component, disabledOptions }
            }
            {...props}
            path={path}
            optionsUrl={optionsUrl}
            optionLabel={optionLabel}
            parentValue={typeof optionsFrom === 'string' ? parents[0] : optionsFrom ? parents : undefined}
            parentLabel={parentLabel}
            recordKey={recordKey}
        />
    );
}

function FileUploadControl({
    component,
    props,
    path,
    context,
}: {
    component: Extract<FieldComponent, { component: 'FileUpload' }>;
    props: ControlProps;
    path: string;
    context: FormContext;
}) {
    const { store, files } = context;
    const { fileNamesField } = component;
    const names = useFormSelector(store, (form) => (fileNamesField ? form.values[fileNamesField] : undefined));
    return (
        <FileUploadField
            component={component}
            {...props}
            target={files?.target}
            path={path}
            urls={files?.urls?.[path]}
            downloadUrls={files?.downloadUrls?.[path]}
            details={files?.details?.[path]}
            names={names}
            person={files?.person}
            trackUpload={store.trackUpload}
        />
    );
}

// A host's control has no read-only state of its own, so a read-only field shows it disabled.
export function HostField({
    component,
    field,
    context,
}: {
    component: CustomField;
    field: FieldSnapshot;
    context: FormContext;
}) {
    const panel = usePanel();
    const path = (context.fieldPath ?? '') + component.name;
    const options = useMemo(() => fieldOptions(context.optionsUrl, path), [context.optionsUrl, path]);
    const target = context.files?.target;
    const track = context.store.trackUpload;
    const upload = useMemo(
        () => fieldUpload({ panelPath: panel.path, target, field: path, track }),
        [panel.path, target, path, track],
    );
    const props: CustomFieldProps = { component, ...controlProps(component, field, context, true), options, upload };
    return (
        <Field data-invalid={!!props.error}>
            <FieldHeading component={component} id={props.id} />
            <HostComponent name={component.component} props={props} fallback={<ControlPlaceholder />} />
            <FieldHelperText component={component} id={props.id} value={props.value} />
            <FieldError id={errorId(props.id)}>{props.error}</FieldError>
        </Field>
    );
}

function controlProps(
    component: FormField,
    { value, state, error }: FieldSnapshot,
    { store, operation, idPrefix = '' }: FormContext,
    disablesReadOnly: boolean,
) {
    const id = idPrefix + component.name;
    return {
        value,
        onChange: (next: FormDataConvertible) => changeField(store, component, next),
        onBlur: () => leaveField(store, component, operation),
        id,
        ariaDescribedBy:
            [hasHelperText(component) && descriptionId(id), hasHint(component) && hintId(id), error && errorId(id)]
                .filter(Boolean)
                .join(' ') || undefined,
        error,
        disabled: isControlDisabled(component, state, operation, disablesReadOnly),
    };
}

// The View page shows the form read-only, and a read-only field is disabled too when its control `disablesReadOnly`.
function isControlDisabled(
    component: FormField,
    state: FieldState,
    operation: Operation,
    disablesReadOnly: boolean,
): boolean {
    return (
        operation === 'view' ||
        state.hidden ||
        state.disabled ||
        isDisabled(component, operation) ||
        (!!component.readOnly && disablesReadOnly)
    );
}

// Core's `inline-label` puts the label beside the control once the field's grid is `sm` wide.
export function inlineLabel(component: FormField, context: FormContext) {
    return component.inlineLabel || context.inlineLabel ? 'inline-label' : undefined;
}

// `required` when `requiredOn` names the page or `requiredWhen` holds.
export function onPage<C extends FormField>(component: C, operation: Operation, requiredWhen: boolean): C {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
}

// Whether the field's control shows a read-only value itself, as a text input does.
function showsReadOnly(component: FieldComponent) {
    switch (component.component) {
        case 'TextInput':
        case 'Textarea':
        case 'Select':
        case 'DateTimePicker':
        case 'TimePicker':
        case 'ColorPicker':
        case 'PhoneInput':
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

function FieldPlaceholder({ component, id }: { component: FieldComponent; id: string }) {
    const labelInside = useLabelInside(component);
    if (labelInside && (component.component === 'Select' || component.component === 'DateTimePicker')) {
        return (
            <Field>
                <LabelledPlaceholder label={component.label} />
            </Field>
        );
    }
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            {component.component === 'Textarea' ? (
                <TextareaPlaceholder rows={component.rows ?? 4} />
            ) : (
                <ControlPlaceholder />
            )}
        </Field>
    );
}

// As tall as the textarea's rows, which size the field until its content does.
function TextareaPlaceholder({ rows }: { rows: number }) {
    return (
        <div
            aria-hidden="true"
            className="animate-pulse rounded-lg border border-input bg-muted/40 text-base md:text-sm"
            style={{ height: `calc(${rows}lh + 1rem + 2px)` }}
        />
    );
}

// As tall as the editor starts, with its toolbar's row.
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
