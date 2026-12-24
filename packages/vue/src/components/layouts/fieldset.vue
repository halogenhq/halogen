<script setup lang="ts">
import type { Fieldset } from '@halogenhq/core';
import { computed } from 'vue';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';

// Without its border, a fieldset's legend reads as a heading, so the group still shows where it starts. A legend is no
// item of the fieldset's gap, so its own margin sets it off the first field. WebKit stretches it across the flex column,
// which takes the border's whole top edge.
const { component } = defineProps<{ component: Fieldset }>();
const contained = computed(() => component.contained ?? true);
</script>

<template>
    <FieldSet :class="cn('min-w-0 gap-3', contained && 'rounded-lg border px-4 pt-1 pb-4')">
        <FieldLegend :variant="contained ? 'label' : 'legend'" :class="cn('w-fit', contained ? 'px-1' : 'mb-3')">
            {{ component.label }}
        </FieldLegend>
        <slot />
    </FieldSet>
</template>
