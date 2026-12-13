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
    type AnyComponent,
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
} from '@halogenhq/core';
import type { UploadTarget } from '@halogenhq/core/upload';
import type { ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import * as checkbox from '@/components/fields/checkbox';
import { FieldHeading, FieldHelperText, hasHelperText, hasHint } from '@/components/fields/field-label';
import * as grid from '@/components/fields/grid';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import { chunks, lazyExport, valueChunk } from '@/components/form-chunks';
import { HostComponent } from '@/components/host-component';
import { Field, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { useLiveField } from '@/hooks/use-live-field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * What a form's file fields upload for: a resource's form or a schema page's, or an action's modal; and the URLs of the
 * files that the record holds, by field path.
 */
export type FormFiles = { target: UploadTarget; urls?: FileUrls };

/** What every component of the form renders with, inside layouts or not: its columns at each container size. */
export type FormContext = {
    store: FormStore;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship fields have chosen, by field. */
    optionLabels: OptionLabels;
    /** The URLs that the record's entries link to, by name. */
    entryUrls: Record<string, string>;
    columns: grid.PerSize<number>;
    /** The route key of the record being edited, which a relationship select that ignores it leaves out. */
    recordKey?: string;
    files?: FormFiles;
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
    /** The components of a repeater's item or a builder's block, in a grid of their own `columns`, one column each. */
    renderItems: (components: AnyComponent[], columns: grid.PerSize<number>, context: FormContext) => ReactNode;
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

/**
 * A date range: the pickers of its two ends, which its `children` hold, each a field of the store that writes its own
 * column and shows its own error.
 */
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

/** The props of a range's end: its picker as the page shows it, with what writes its column. */
function useRangeEnd(component: PickerComponent, context: FormContext) {
    const { operation, states } = context.store;
    const state = states.get(component.name) ?? settled;
    const live = useLiveField(context.store, component);
    const onPageComponent = onPage(component, operation, state.required);
    return { component: onPageComponent, ...controlProps(onPageComponent, state, context, false, live) };
}

/** The field as a group around it shows it: fused fields keep their labels for screen readers alone. */
export function inGroup<C extends FormField>(component: C, context: FormContext): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

type BuiltinFieldProps = {
    component: Exclude<FieldComponent, { component: 'Hidden' }>;
    state: FieldState;
    context: FormContext;
};

/** A built-in field, which holds its place with its label while its control's chunk loads. */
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
            const columns = grid.gridColumns(component.table?.length ? {} : component.columns);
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
                        context.renderItems(block.children, grid.gridColumns(block.columns), {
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

/**
 * A host's field: the control that its asset module registers, with the props of a built-in's, inside the field's
 * label, helper text and error. A control has no read-only state of its own, so a read-only field shows it disabled.
 */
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

/**
 * What a field's control renders with, but its schema: its value in the store and the `live` `onChange` and `onBlur`
 * that write it, its id, the ids that describe it, its error, and whether it is disabled, which a read-only field is
 * too when its control `disablesReadOnly`.
 */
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

/**
 * Once its grid is `sm` wide, the classes that put a field's label beside its control when the field or a layout
 * around it asks to: the field's heading takes the first of three columns, and its control, helper text and error the
 * other two, under one another. A heading that holds more than its label, such as a hint or hint actions, spans the
 * three columns as a subgrid instead, its label in the first and the rest in the others, above the control, so that
 * nothing of it covers the control. A field drawn in a row, such as a toggle beside its label, keeps its own layout in
 * the control's two columns, in line with the other fields' controls. A popup that renders in place keeps out of the
 * grid. The control's rule leaves the heading out, as the two rules weigh the same and the later would move it.
 */
export function inlineLabel(component: FormField, context: FormContext) {
    if (!component.inlineLabel && !context.inlineLabel) return undefined;
    return cn(
        '@sm:[&>[role=group]:not([data-orientation=horizontal])]:grid @sm:[&>[role=group]:not([data-orientation=horizontal])]:grid-cols-3 @sm:[&>[role=group]:not([data-orientation=horizontal])]:items-start @sm:[&>[role=group]:not([data-orientation=horizontal])]:gap-x-4',
        '@sm:[&>[role=group]:not([data-orientation=horizontal])>:not([popover],:first-child)]:col-span-2 @sm:[&>[role=group]:not([data-orientation=horizontal])>:not([popover],:first-child)]:col-start-2',
        '@sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child]:col-span-1 @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child]:col-start-1 @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child]:row-start-1 @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child]:pt-2',
        '@sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child:has(>:nth-child(2))]:col-span-3 @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child:has(>:nth-child(2))]:grid @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child:has(>:nth-child(2))]:grid-cols-subgrid @sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child:has(>:nth-child(2))]:pt-0',
        '@sm:[&>[role=group]:not([data-orientation=horizontal])>:first-child:has(>:nth-child(2))>:last-child]:col-end-4',
        '@sm:[&:has(>[role=group][data-orientation=horizontal])]:grid @sm:[&:has(>[role=group][data-orientation=horizontal])]:grid-cols-3 @sm:[&:has(>[role=group][data-orientation=horizontal])]:gap-x-4',
        '@sm:[&>[role=group][data-orientation=horizontal]]:col-span-2 @sm:[&>[role=group][data-orientation=horizontal]]:col-start-2',
    );
}

/** The field as `operation`'s page shows it: `required` there when `requiredOn` names the page or `requiredWhen` holds. */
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

/**
 * Holds a control's place while its chunk loads, as tall as the registry's input: `h-8`, and on a coarse pointer the
 * control height that the fields grow to.
 */
function ControlPlaceholder() {
    return (
        <div
            aria-hidden="true"
            className="h-8 animate-pulse rounded-lg border border-input bg-muted/40 pointer-coarse:h-(--control-h) motion-reduce:animate-none"
        />
    );
}

/** Holds a date range's place while its chunk loads: its two ends' rows, each a label above a control. */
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

/** Holds a built-in field's place while its control's chunk loads: its label, and a control's box. */
function FieldPlaceholder({ component, id }: { component: FieldBase; id: string }) {
    return (
        <Field>
            <FieldHeading component={component} id={id} />
            <ControlPlaceholder />
        </Field>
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
