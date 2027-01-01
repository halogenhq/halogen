<script module lang="ts">
    import type { Component } from 'svelte';
    import CheckboxField from '@/components/fields/checkbox.svelte';
    import CheckboxListField from '@/components/fields/checkbox-list.svelte';
    import RadioField from '@/components/fields/radio.svelte';
    import TextInputField from '@/components/fields/text-input.svelte';
    import TextareaField from '@/components/fields/textarea.svelte';
    import { ToggleField } from '@/components/fields/toggle';
    import ToggleButtonsField from '@/components/fields/toggle-buttons.svelte';
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';
    import type { BuiltinControl } from './context';
    import FileUploadControl from './file-upload-control.svelte';
    import SelectControl from './select-control.svelte';

    const FieldValue = lazyPart(chunks.value, 'FieldValue');

    const CONTROLS: Record<BuiltinControl['component'], Component<any>> = {
        TextInput: TextInputField,
        Checkbox: CheckboxField,
        Toggle: ToggleField,
        Select: SelectControl,
        FileUpload: FileUploadControl,
        Textarea: TextareaField,
        TreeSelect: lazyPart(chunks.TreeSelect, 'TreeSelectField'),
        DateTimePicker: lazyPart(chunks.DateTimePicker, 'DateTimePickerField'),
        TimePicker: lazyPart(chunks.TimePicker, 'TimePickerField'),
        CheckboxList: CheckboxListField,
        Radio: RadioField,
        ToggleButtons: ToggleButtonsField,
        TagsInput: lazyPart(chunks.TagsInput, 'TagsInputField'),
        KeyValue: lazyPart(chunks.KeyValue, 'KeyValueField'),
        ColorPicker: lazyPart(chunks.ColorPicker, 'ColorPickerField'),
        IconPicker: lazyPart(chunks.IconPicker, 'IconPickerField'),
        PhoneInput: lazyPart(chunks.PhoneInput, 'PhoneInputField'),
        OneTimeCodeInput: lazyPart(chunks.OneTimeCodeInput, 'OneTimeCodeInputField'),
        Slider: lazyPart(chunks.Slider, 'SliderField'),
        RichEditor: lazyPart(chunks.RichEditor, 'RichEditorField'),
        MarkdownEditor: lazyPart(chunks.MarkdownEditor, 'MarkdownEditorField'),
        CodeEditor: lazyPart(chunks.CodeEditor, 'CodeEditorField'),
    };
</script>

<script lang="ts">
    import { chosenOptionLabel, isPresented, type FieldSnapshot } from '@halogenhq/core';
    import { controlProps, showsReadOnly } from '@halogenhq/core/form-control';
    import { untrack } from 'svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { FormContext } from './context';

    let { component, field, context }: { component: BuiltinControl; field: FieldSnapshot; context: FormContext } =
        $props();
    const path = $derived((context.fieldPath ?? '') + component.name);

    // The type of a polymorphic relation that the item holds, which names its record among the items' labels.
    const parent = useFormSelector(
        untrack(() => context.store),
        (form) =>
            component.component === 'Select' && typeof component.optionsFrom === 'string'
                ? form.values[component.optionsFrom]
                : undefined,
    );
    const optionLabel = $derived(
        chosenOptionLabel(context.optionLabels[path], field.value, context.fieldPath !== undefined, parent.current),
    );

    // A control with a read-only state shows the value as it is, and any other control disabled.
    const shared = $derived(controlProps(component, field, context, !showsReadOnly(component)));

    // What a control takes beside those.
    const own = $derived.by(() => {
        const { store, resourceUrl, optionsUrl, optionLabels, recordKey, files } = context;
        switch (component.component) {
            case 'Select':
                return { patched: field.patch?.options, path, optionLabel, context };
            case 'FileUpload':
                return { path, context };
            case 'TreeSelect': {
                const label = optionLabels[component.name];
                return { optionsUrl, optionLabel: typeof label === 'string' ? label : undefined, recordKey };
            }
            case 'CheckboxList':
                return { optionsUrl, recordKey };
            case 'IconPicker':
            case 'TagsInput':
                return { optionsUrl, path, recordKey };
            case 'RichEditor':
                return {
                    target: files?.target,
                    path,
                    urls: files?.urls?.[path],
                    trackUpload: store.trackUpload,
                    resourceUrl,
                    recordKey,
                };
            case 'MarkdownEditor':
                return { target: files?.target, path, trackUpload: store.trackUpload };
            default:
                return {};
        }
    });
    const Control = $derived(CONTROLS[component.component]);
</script>

<!-- A View page without an infolist shows each field's value as an entry would, with no control. -->
{#if context.operation === 'view' && isPresented(component)}
    <FieldValue
        {component}
        value={field.value}
        {optionLabel}
        resourceUrl={context.resourceUrl}
        recordKey={context.recordKey}
        idPrefix={context.idPrefix}
    />
{:else}
    <Control {component} {...shared} {...own} />
{/if}
