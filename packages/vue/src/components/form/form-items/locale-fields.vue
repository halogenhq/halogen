<script setup lang="ts">
import type { CustomField } from '@halogenhq/core';
import { computed } from 'vue';
import type { BuiltinControl, FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import OneField from './one-field.vue';

// The field in the form's locale and in the `second` one, side by side where the row has room for both. The row is the
// form's whole width, whatever part of it the field takes alone.
const { component, context, second } = defineProps<{
    component: CustomField | BuiltinControl;
    context: FormContext;
    second: string;
}>();
const hidden = useFormSelector(context.store, (_, shown) => shown.getField(component.name).state.hidden);
const beside = computed(() => ({
    ...context,
    store: context.store.inLocale(second),
    idPrefix: `${context.idPrefix ?? ''}${second}.`,
}));
</script>

<template>
    <div :hidden="hidden" data-halogen-locales="" class="@container/locales col-span-full! min-w-0">
        <div class="grid items-start gap-x-4 gap-y-5 @lg/locales:grid-cols-2">
            <OneField :component="component" :context="context" />
            <OneField :component="component" :context="beside" />
        </div>
    </div>
</template>
