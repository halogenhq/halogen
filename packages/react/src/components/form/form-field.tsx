import {
    chosenOptionLabel,
    errorId,
    fieldOptions,
    fieldUrl,
    isBuiltin,
    isPresented,
    siblingChoices,
    unreachable,
    type Component,
    type BuiltinComponent,
    type CustomField,
    type CustomFieldProps,
    type DateRangePicker,
    type DateTimePicker,
    type FieldComponent,
    type FieldSnapshot,
    type FieldState,
    type FormStore,
    type Operation,
    type OptionLabel,
    type OptionLabels,
    type SelectOption,
} from '@halogenhq/core';
import { offeredValue, optionsNotice, parentKeys, withGoneOptions } from '@halogenhq/core/choices';
import { controlProps, isControlDisabled, onPage, showsReadOnly, hasRoomForLabel } from '@halogenhq/core/form-control';
import type { PerSize } from '@halogenhq/core/grid';
import { fieldUpload, type FormFiles } from '@halogenhq/core/upload';
import { useMemo, useState, type CSSProperties, type ReactNode } from 'react';
import { BrowserSuspense, Suspense } from '@/components/suspense';
import * as checkbox from '@/components/fields/checkbox';
import * as checkboxList from '@/components/fields/checkbox-list';
import { FieldFrame } from '@/components/fields/field-frame';
import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
import * as radio from '@/components/fields/radio';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import * as toggleButtons from '@/components/fields/toggle-buttons';
import { chunks } from '@/components/form/form-chunks';
import { ControlPlaceholder, FramedPlaceholder, RangeFieldPlaceholder } from '@/components/form/field-placeholder';
import { HostComponent } from '@/components/host-component';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { useDependentOptions } from '@/hooks/use-dependent-options';
import { useFormField, useFormSelector } from '@/hooks/use-form-store';
import { useOptionParents } from '@/hooks/use-option-parents';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { lazyExport } from '@/lib/lazy';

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
    // The record that the form edits, which every request of a field names.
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

const SelectField = lazyExport(chunks.Select, 'SelectField');
const TreeSelectField = lazyExport(chunks.TreeSelect, 'TreeSelectField');
const DateTimePickerField = lazyExport(chunks.DateTimePicker, 'DateTimePickerField');
const SharedZoneField = lazyExport(chunks.DateTimePicker, 'SharedZoneField');
const DateRangePickerField = lazyExport(chunks.DateRangePicker, 'DateRangePickerField');
const TimePickerField = lazyExport(chunks.TimePicker, 'TimePickerField');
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
const FieldValue = lazyExport(chunks.value, 'FieldValue');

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
    const hidden = useFormSelector(store, (_, shown) => inputs.every(({ name }) => shown.getField(name).state.hidden));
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

export type ListComponent = Extract<FieldComponent, { component: 'Repeater' | 'Builder' }>;

type BuiltinFieldProps = {
    component: Exclude<FieldComponent, ListComponent | { component: 'Hidden' }>;
    field: FieldSnapshot;
    context: FormContext;
};

// These come with the form, frame and all.
const STATIC = new Set<FieldComponent['component']>([
    'TextInput',
    'Textarea',
    'Checkbox',
    'CheckboxList',
    'Radio',
    'Toggle',
]);
const GROUPS = new Set<FieldComponent['component']>(['ToggleButtons', 'KeyValue']);
const EDITORS = new Set<FieldComponent['component']>(['RichEditor', 'MarkdownEditor', 'CodeEditor']);

// The field draws its words around the control, whose placeholder holds its place while its chunk loads.
export function BuiltinField(props: BuiltinFieldProps) {
    const { component, field, context } = props;
    const labelInside = useControlLabelInside(component);
    const id = (context.idPrefix ?? '') + component.name;
    const disabled = isControlDisabled(component, field.state, context.operation, !showsReadOnly(component));
    const control = <Control {...props} />;
    // An entry draws its own label, and a slider's stands in one row with its value.
    if ((context.operation === 'view' && isPresented(component)) || component.component === 'Slider')
        return <Suspense fallback={<FieldPlaceholder component={component} id={id} />}>{control}</Suspense>;
    if (STATIC.has(component.component)) return control;
    const Boundary = EDITORS.has(component.component) ? BrowserSuspense : Suspense;
    return (
        <FieldFrame
            component={component}
            id={id}
            value={field.value}
            error={field.error}
            disabled={disabled}
            labelInside={labelInside}
            group={GROUPS.has(component.component)}
        >
            <Boundary
                fallback={
                    <FramedPlaceholder
                        component={component}
                        value={field.value}
                        disabled={disabled}
                        labelInside={labelInside}
                    />
                }
            >
                {control}
            </Boundary>
        </FieldFrame>
    );
}

function useControlLabelInside(component: BuiltinFieldProps['component']): boolean {
    const inside = useLabelInside(component);
    if (component.component === 'Select') return inside && hasRoomForLabel(component);
    return inside && component.component === 'DateTimePicker' && !component.native;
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
            <FieldValue
                component={component}
                value={field.value}
                optionLabel={optionLabel}
                resourceUrl={resourceUrl}
                recordKey={recordKey}
                idPrefix={context.idPrefix}
            />
        );
    }
    // A control with a read-only state shows the value as it is, and any other control disabled.
    const props = controlProps(component, field, context, !showsReadOnly(component));
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} {...props} />;
        case 'Textarea':
            return <textarea.TextareaField component={component} {...props} />;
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
        case 'Radio':
        case 'ToggleButtons':
            return <ChoiceControl component={component} props={props} path={path} context={context} />;
        case 'TagsInput':
            return (
                <TagsInputField
                    component={component}
                    {...props}
                    optionsUrl={optionsUrl}
                    path={path}
                    recordKey={recordKey}
                />
            );
        case 'KeyValue':
            return <KeyValueField component={component} {...props} />;
        case 'ColorPicker':
            return <ColorPickerField component={component} {...props} />;
        case 'IconPicker':
            return (
                <IconPickerField
                    component={component}
                    {...props}
                    optionsUrl={optionsUrl}
                    path={path}
                    recordKey={recordKey}
                />
            );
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
                    recordKey={recordKey}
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
    const parent = useOptionParents(store, optionsFrom);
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
            parentValue={parent.value}
            parentLabel={parent.label}
            recordKey={recordKey}
        />
    );
}

type ChoiceComponent = Extract<FieldComponent, { component: 'CheckboxList' | 'Radio' | 'ToggleButtons' }>;

// With `optionsFrom`, the field shows what the values of those fields offer, and only a choice among them.
function ChoiceControl({
    component,
    props,
    path,
    context,
}: {
    component: ChoiceComponent;
    props: ControlProps;
    path: string;
    context: FormContext;
}) {
    const { store, optionsUrl, recordKey } = context;
    const { optionsFrom } = component;
    const t = useTranslator();
    const parent = useOptionParents(store, optionsFrom);
    const parents = parentKeys(optionsFrom, parent.value);
    const url = optionsFrom ? fieldUrl(optionsUrl, path, 'options', recordKey) : null;
    const found = useDependentOptions(url, parents, props.value, props.onChange);
    // One that the user unchecks stays, so that they can check it again.
    const [started] = useState(props.value);
    const fixed = useMemo(() => withGoneOptions(component, [started, props.value]), [component, started, props.value]);
    const shown = found ? { ...component, options: found.options } : fixed;
    const notice = found && optionsNotice(found, t, parents === null && !props.disabled ? parent.label : undefined);
    const control = found
        ? { ...props, value: offeredValue(props.value, found.options), disabled: props.disabled || found.loading }
        : props;
    switch (shown.component) {
        case 'CheckboxList':
            return (
                <checkboxList.CheckboxListField
                    component={shown}
                    {...control}
                    optionsUrl={optionsUrl}
                    recordKey={recordKey}
                    notice={notice}
                />
            );
        case 'Radio':
            return <radio.RadioField component={shown} {...control} notice={notice} />;
        case 'ToggleButtons':
            return (
                <>
                    <toggleButtons.ToggleButtonsField component={shown} {...control} />
                    {notice && <FieldDescription role={notice.role}>{notice.text}</FieldDescription>}
                </>
            );
    }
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
    const uploads = useFormSelector(store, (form) => form.uploads[component.name]);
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
            store={store}
            uploads={uploads}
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
    const { optionsUrl, recordKey } = context;
    const options = useMemo(() => fieldOptions(optionsUrl, path, recordKey), [optionsUrl, path, recordKey]);
    const target = context.files?.target;
    const track = context.store.trackUpload;
    const upload = useMemo(
        () => fieldUpload({ panelPath: panel.path, target, field: path, track }),
        [panel.path, target, path, track],
    );
    const { id, ariaDescribedBy, ...control } = controlProps(component, field, context, true);
    return (
        <Field data-invalid={!!control.error}>
            <FieldHeading component={component} id={id} />
            <HostComponent<CustomFieldProps>
                name={component.component}
                props={{
                    component,
                    props: component.props,
                    ...control,
                    controlId: id,
                    describedBy: ariaDescribedBy,
                    options,
                    upload,
                }}
                fallback={<ControlPlaceholder />}
            />
            <FieldHelperText component={component} id={id} value={control.value} />
            <FieldError id={errorId(id)}>{control.error}</FieldError>
        </Field>
    );
}

function FieldPlaceholder({ component, id }: { component: FieldComponent; id: string }) {
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            <ControlPlaceholder />
        </Field>
    );
}
