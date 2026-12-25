<script setup lang="ts">
import { onPage } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import { inGroup, ListField, type FormContext, type ListComponent } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import FieldBox from './field-box.vue';

const { component, context } = defineProps<{ component: ListComponent; context: FormContext }>();
const { store } = context;
const state = useFormSelector(store, (_, shown) => shown.getField(component.name).state);
const error = useFormSelector(store, (form) => form.errors[component.name]);
const shown = computed(() => inGroup(onPage(component, context.operation, state.value.required), context));
</script>

<template>
    <FieldBox :component="component" :state="state" :error="error" :context="context">
        <ListField :component="shown" :state="state" :error="error" :context="context" />
    </FieldBox>
</template>
