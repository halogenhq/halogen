<script lang="ts">
import type { Component } from 'vue';
import CheckboxField from '@/components/fields/checkbox.vue';
import CheckboxListField from '@/components/fields/checkbox-list.vue';
import RadioField from '@/components/fields/radio.vue';
import TextInputField from '@/components/fields/text-input.vue';
import TextareaField from '@/components/fields/textarea.vue';
import { ToggleField } from '@/components/fields/toggle';
import ToggleButtonsField from '@/components/fields/toggle-buttons.vue';
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';
import type { BuiltinControl } from './context';
import FileUploadControl from './file-upload-control.vue';
import SelectControl from './select-control.vue';

const FieldValue = lazyPart(chunks.value);

const CONTROLS: Record<BuiltinControl['component'], Component> = {
    TextInput: TextInputField,
    Checkbox: CheckboxField,
    Toggle: ToggleField,
    Select: SelectControl,
    FileUpload: FileUploadControl,
    Textarea: TextareaField,
    TreeSelect: lazyPart(chunks.TreeSelect),
    DateTimePicker: lazyPart(chunks.DateTimePicker),
    TimePicker: lazyPart(chunks.TimePicker),
    CheckboxList: CheckboxListField,
    Radio: RadioField,
    ToggleButtons: ToggleButtonsField,
    TagsInput: lazyPart(chunks.TagsInput),
    KeyValue: lazyPart(chunks.KeyValue),
    ColorPicker: lazyPart(chunks.ColorPicker),
    IconPicker: lazyPart(chunks.IconPicker),
    PhoneInput: lazyPart(chunks.PhoneInput),
    OneTimeCodeInput: lazyPart(chunks.OneTimeCodeInput),
    Slider: lazyPart(chunks.Slider),
    RichEditor: lazyPart(chunks.RichEditor),
    MarkdownEditor: lazyPart(chunks.MarkdownEditor),
    CodeEditor: lazyPart(chunks.CodeEditor),
};
</script>

<script setup lang="ts">
import { chosenOptionLabel, isPresented, type FieldSnapshot } from '@halogenhq/core';
import { controlProps, showsReadOnly } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import { useFormSelector } from '@/lib/use-form-store';
import type { FormContext } from './context';

const { component, field, context } = defineProps<{
    component: BuiltinControl;
    field: FieldSnapshot;
    context: FormContext;
}>();

const path = computed(() => (context.fieldPath ?? '') + component.name);
// The type of a polymorphic relation that the item holds, which names its record among the items' labels.
const parent = useFormSelector(context.store, (form) =>
    component.component === 'Select' && typeof component.optionsFrom === 'string'
        ? form.values[component.optionsFrom]
        : undefined,
);
const optionLabel = computed(() =>
    chosenOptionLabel(context.optionLabels[path.value], field.value, context.fieldPath !== undefined, parent.value),
);

// A control with a read-only state shows the value as it is, and any other control disabled.
const shared = computed(() => controlProps(component, field, context, !showsReadOnly(component)));

// What a control takes beside those.
const own = computed(() => {
    const { store, resourceUrl, optionsUrl, optionLabels, recordKey, files } = context;
    switch (component.component) {
        case 'Select':
            return { patched: field.patch?.options, path: path.value, optionLabel: optionLabel.value, context };
        case 'FileUpload':
            return { path: path.value, context };
        case 'TreeSelect': {
            const label = optionLabels[component.name];
            return { optionsUrl, optionLabel: typeof label === 'string' ? label : undefined, recordKey };
        }
        case 'CheckboxList':
            return { optionsUrl, recordKey };
        case 'IconPicker':
        case 'TagsInput':
            return { optionsUrl, path: path.value, recordKey };
        case 'RichEditor':
            return {
                target: files?.target,
                path: path.value,
                urls: files?.urls?.[path.value],
                trackUpload: store.trackUpload,
                resourceUrl,
                recordKey,
            };
        case 'MarkdownEditor':
            return { target: files?.target, path: path.value, trackUpload: store.trackUpload };
        default:
            return {};
    }
});
</script>

<template>
    <!-- A View page without an infolist shows each field's value as an entry would, with no control. -->
    <FieldValue
        v-if="context.operation === 'view' && isPresented(component)"
        :component="component"
        :value="field.value"
        :option-label="optionLabel"
        :resource-url="context.resourceUrl"
        :record-key="context.recordKey"
        :id-prefix="context.idPrefix"
    />
    <component :is="CONTROLS[component.component]" v-else :component="component" v-bind="{ ...shared, ...own }" />
</template>
