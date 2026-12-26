<script setup lang="ts">
import { errorId, fieldOptions, type CustomField, type CustomFieldProps, type FieldSnapshot } from '@halogenhq/core';
import { controlProps } from '@halogenhq/core/form-control';
import { fieldUpload } from '@halogenhq/core/upload';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ControlPlaceholder } from '@/components/form/field-placeholder';
import HostComponent from '@/components/host-component.vue';
import { Field, FieldError } from '@/components/ui/field';
import { usePanel } from '@/lib/panel-context';
import type { FormContext } from './context';

// A host's control has no read-only state of its own, so a read-only field shows it disabled.
const { component, field, context } = defineProps<{
    component: CustomField;
    field: FieldSnapshot;
    context: FormContext;
}>();
const panel = usePanel();
const path = computed(() => (context.fieldPath ?? '') + component.name);
const options = computed(() => fieldOptions(context.optionsUrl, path.value, context.recordKey));
const upload = computed(() =>
    fieldUpload({
        panelPath: panel.value.path,
        target: context.files?.target,
        field: path.value,
        track: context.store.trackUpload,
    }),
);
const control = computed<CustomFieldProps>(() => {
    const { id, ariaDescribedBy, ...props } = controlProps(component, field, context, true);
    return {
        component,
        props: component.props,
        ...props,
        controlId: id,
        describedBy: ariaDescribedBy,
        options: options.value,
        upload: upload.value,
    };
});
</script>

<template>
    <Field :data-invalid="!!control.error">
        <FieldHeading :id="control.controlId" :component="component" />
        <HostComponent :name="component.component" :props="control">
            <template #fallback><ControlPlaceholder /></template>
        </HostComponent>
        <FieldHelperText :id="control.controlId" :component="component" :value="control.value" />
        <FieldError :id="errorId(control.controlId)">{{ control.error }}</FieldError>
    </Field>
</template>
