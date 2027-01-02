<script setup lang="ts">
import type { FusedGroup } from '@halogenhq/core';
import { describedBy, groupField } from '@halogenhq/core/form-control';
import { computed, useId } from 'vue';
import { Placeholder } from '@/components/columns/placeholder';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { FieldSet } from '@/components/ui/field';

// Each field reads its own error from its control, through `aria-describedby`, so the list of errors under the box is
// for sighted users. Read-only, the group is one value, so a group without any shows one placeholder.
const { component, readOnly } = defineProps<{
    component: FusedGroup;
    // In the fields' order.
    errors: string[];
    readOnly?: boolean;
    // Whether none of the fields has a value.
    blank?: boolean;
}>();
const id = useId();
const field = computed(() => groupField(component, readOnly));
</script>

<template>
    <FieldSet class="min-w-0 gap-2" :aria-describedby="describedBy(field, id)">
        <FieldHeading :id="id" :component="field" :legend-id="`${id}-legend`" />
        <p v-if="readOnly && blank" class="text-sm"><Placeholder /></p>
        <div v-else data-slot="fused-group" class="fused-group [&_[data-slot=field-error]]:sr-only"><slot /></div>
        <FieldHelperText :id="id" :component="field" />
        <ul v-if="errors.length > 0" aria-hidden="true" class="flex flex-col gap-1 text-sm text-destructive">
            <li v-for="error in errors" :key="error">{{ error }}</li>
        </ul>
    </FieldSet>
</template>
