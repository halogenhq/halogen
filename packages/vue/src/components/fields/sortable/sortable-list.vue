<script setup lang="ts">
import { sortableMessage, type SortableOptions } from '@halogenhq/core/sortable';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { parts } from './parts';

// Core's `sortable` primitive, whose keys `SortableInstructions` describe to screen readers. The `render` slot draws the
// list as another element, such as a table's body, and the default one its items in the `order` that a move shows while
// an item is up.
const { keys, orientation, preview, step } = defineProps<{
    // The keys of the items, in order.
    keys: string[];
    orientation?: SortableOptions['orientation'];
    preview?: boolean;
    step?: SortableOptions['step'];
}>();
// Runs once a move of the item `moved` drops.
const emit = defineEmits<{ reorder: [keys: string[], moved: string] }>();
defineSlots<{
    default: (scope: { order: string[] }) => unknown;
    render?: (scope: { props: Record<string, unknown>; children: unknown }) => unknown;
}>();
const t = useTranslator();
const message = computed(() => sortableMessage(t));
</script>

<template>
    <parts.Root
        :value="keys"
        :orientation="orientation"
        :preview="preview"
        :step="step"
        :message="message"
        @value-change="(next, { moved }) => emit('reorder', next, moved)"
    >
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="{ state }"><slot :order="state.order" /></template>
    </parts.Root>
</template>
