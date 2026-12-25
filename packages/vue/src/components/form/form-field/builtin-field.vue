<script setup lang="ts">
import { isPresented, type FieldSnapshot } from '@halogenhq/core';
import { isControlDisabled, showsReadOnly } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import BrowserSuspense from '@/components/browser-suspense.vue';
import FieldFrame from '@/components/fields/field-frame.vue';
import { useControlLabelInside } from '@/components/fields/field-label';
import { FramedPlaceholder } from '@/components/form/field-placeholder';
import PartSuspense from '@/components/suspense.vue';
import { EDITORS, GROUPS, STATIC, type BuiltinControl, type FormContext } from './context';
import FieldControl from './field-control.vue';
import FieldPlaceholder from './field-placeholder.vue';

// The field draws its words around the control, whose placeholder holds its place while its chunk loads.
const { component, field, context } = defineProps<{
    component: BuiltinControl;
    field: FieldSnapshot;
    context: FormContext;
}>();
const labelInside = useControlLabelInside(() => component);
const id = computed(() => (context.idPrefix ?? '') + component.name);
const disabled = computed(() =>
    isControlDisabled(component, field.state, context.operation, !showsReadOnly(component)),
);
// An entry draws its own label, and a slider's stands in one row with its value.
const isWhole = computed(
    () => (context.operation === 'view' && isPresented(component)) || component.component === 'Slider',
);
</script>

<template>
    <PartSuspense v-if="isWhole">
        <FieldControl :component="component" :field="field" :context="context" />
        <template #fallback><FieldPlaceholder :id="id" :component="component" /></template>
    </PartSuspense>
    <FieldControl
        v-else-if="STATIC.has(component.component)"
        :component="component"
        :field="field"
        :context="context"
    />
    <FieldFrame
        v-else
        :id="id"
        :component="component"
        :value="field.value"
        :error="field.error"
        :disabled="disabled"
        :label-inside="labelInside"
        :group="GROUPS.has(component.component)"
    >
        <component :is="EDITORS.has(component.component) ? BrowserSuspense : PartSuspense">
            <FieldControl :component="component" :field="field" :context="context" />
            <template #fallback>
                <FramedPlaceholder
                    :component="component"
                    :value="field.value"
                    :disabled="disabled"
                    :label-inside="labelInside"
                />
            </template>
        </component>
    </FieldFrame>
</template>
