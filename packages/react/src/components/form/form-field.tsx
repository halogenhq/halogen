import {
    chosenOptionLabel,
    descriptionId,
    errorId,
    hintId,
    isBuiltin,
    isDisabled,
    isPresented,
    siblingChoices,
    unreachable,
    type Component,
    type BuiltinComponent,
    type CustomField,
    type CustomFieldProps,
    type DateRangePicker,
    type FieldBase,
    type FieldComponent,
    type FieldState,
    type FileUrls,
    type FormField,
    type FormStore,
    type Operation,
    type OptionLabels,
    type UploadTarget,
} from '@halogenhq/core';
import { gridColumns, type PerSize } from '@halogenhq/core/grid';
import type { ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import * as checkbox from '@/components/fields/checkbox';
import { FieldHeading, FieldHelperText, hasHelperText, hasHint } from '@/components/fields/field-label';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import { chunks, valueChunk } from '@/components/form/form-chunks';
import { HostComponent } from '@/components/host-component';
import { Field, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { useLiveField } from '@/hooks/use-live-field';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// `target` is what the file fields upload for: a resource's form or a schema page's, or an action's modal. `urls` holds
// the record's files, by field path.
export type FormFiles = { target: UploadTarget; urls?: FileUrls };

// Inside layouts or not.
export type FormContext = {
    store: FormStore;
    // Relationship selects search their options under it.
    resourceUrl: string;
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
    // The other items of the list, of the same type of block.
    siblings?: Record<string, unknown>[];
    // A layout around the components puts their fields' labels beside their inputs.
    inlineLabel?: boolean;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Each label of fields fused into one control is for screen readers alone.
    fused?: boolean;
    // In a grid of their own `columns`, one column each.
    renderItems: (components: Component[], columns: PerSize<number>, context: FormContext) => ReactNode;
};

export const settled: FieldState = { hidden: false, required: false, disabled: false };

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
        <Suspense
            fallback={
                <FieldSet className="gap-2">
                    <FieldLegend variant="label">{component.label}</FieldLegend>
                    <RangePlaceholder start={start.label} end={end.label} />
                </FieldSet>
            }
        >
            <DateRangePickerField component={component} start={startEnd} end={endEnd} />
        </Suspense>
    );
}

type PickerComponent = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

function useRangeEnd(component: PickerComponent, context: FormContext) {
    const { operation, states } = context.store;
    const state = states.get(component.name) ?? settled;
    const live = useLiveField(context.store, component);
    const onPageComponent = onPage(component, operation, state.required);
    return { component: onPageComponent, ...controlProps(onPageComponent, state, context, false, live) };
}

// Fused fields keep their labels for screen readers alone.
export function inGroup<C extends FormField>(component: C, context: FormContext): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

type BuiltinFieldProps = {
    component: Exclude<FieldComponent, { component: 'Hidden' }>;
    state: FieldState;
    context: FormContext;
};

// Holds its place with its label while its control's chunk loads.
export function BuiltinField(props: BuiltinFieldProps) {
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
    // A control with a read-only state shows the value as it is, and any other control disabled.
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
                component.distinctSiblingOptions && context.siblings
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
                                  relationship: undefined,
                                  optionsFrom: undefined,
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
            const columns = gridColumns(component.table?.length ? {} : component.columns);
            return (
                <RepeaterField
                    component={component}
                    {...props}
                    store={store}
                    renderItem={(item, idPrefix, siblings, components = component.children) =>
                        context.renderItems(components, columns, {
                            ...context,
                            store: item,
                            idPrefix,
                            fieldPath: `${path}.`,
                            siblings,
                            nested: true,
                            fused: false,
                        })
                    }
                />
            );
        }
        case 'Builder':
            return (
                <BuilderField
                    component={component}
                    {...props}
                    store={store}
                    renderBlock={(block, item, idPrefix, siblings) =>
                        context.renderItems(block.children, gridColumns(block.columns), {
                            ...context,
                            store: item,
                            idPrefix,
                            fieldPath: `${path}.${block.name}.`,
                            siblings,
                            nested: true,
                            fused: false,
                        })
                    }
                />
            );
        default:
            return unreachable(component);
    }
}

// A host's control has no read-only state of its own, so a read-only field shows it disabled.
export function HostField({
    component,
    state,
    context,
}: {
    component: CustomField;
    state: FieldState;
    context: FormContext;
}) {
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

// A read-only field is disabled too when its control `disablesReadOnly`.
function controlProps(
    component: FormField,
    state: FieldState,
    context: FormContext,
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

function ControlPlaceholder() {
    return (
        <div
            aria-hidden="true"
            className="h-control animate-pulse rounded-lg border border-input bg-muted/40 motion-reduce:animate-none"
        />
    );
}

function RangePlaceholder({ start, end }: { start: string; end: string }) {
    return (
        <div aria-hidden="true" className="flex flex-wrap items-start gap-x-3 gap-y-2">
            {[start, end].map((label) => (
                <div key={label} className="flex min-w-40 flex-col gap-1.5">
                    <span className="flex min-h-5 items-center text-sm font-medium">{label}</span>
                    <ControlPlaceholder />
                </div>
            ))}
        </div>
    );
}

function FieldPlaceholder({ component, id }: { component: FieldBase; id: string }) {
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            <ControlPlaceholder />
        </Field>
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
