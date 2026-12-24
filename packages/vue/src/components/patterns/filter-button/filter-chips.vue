<script setup lang="ts" generic="Chip extends FilterChip">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import FilterChipList, { type FilterChip } from './filter-chip-list.vue';

defineOptions({ inheritAttrs: false });

// The indicators of the active filters, a chip each, whose button removes it, with the default slot after them, such as
// a Reset that removes them all.
const { chips, class: className } = defineProps<{ chips: Chip[]; class?: HTMLAttributes['class'] }>();
defineSlots<{
    default?: () => unknown;
    // A button that opens what the chip says, in the label's place. A chip that it draws nothing for keeps its label.
    editor?: (scope: { chip: Chip }) => unknown;
}>();
</script>

<template>
    <div v-if="$slots.default" :class="cn('flex flex-wrap items-center gap-2', className)">
        <FilterChipList :chips="chips">
            <template v-if="$slots.editor" #editor="scope"><slot name="editor" v-bind="scope" /></template>
        </FilterChipList>
        <slot />
    </div>
    <FilterChipList v-else :chips="chips">
        <template v-if="$slots.editor" #editor="scope"><slot name="editor" v-bind="scope" /></template>
    </FilterChipList>
</template>
