<script lang="ts">
// A chip that reorders takes the inset of the registry's own.
export const CHIPS_BOX = 'has-data-[slot=sortable-item]:px-1';
</script>

<script setup lang="ts">
import { useId, type HTMLAttributes } from 'vue';
import { SortableInstructions, SortableList } from '@/components/fields/sortable';
import ValueChip from '@/components/fields/value-chip.vue';
import { ComboboxValue } from '@/components/ui/combobox';

// The chips of what a multiple combobox holds, whose default slot draws a chip's text. A `reorderable` one has a handle,
// which the pointer drags and the keyboard moves, and with `buttons` two arrows, for who can use neither.
const {
    nameOf,
    removeLabel,
    class: className,
} = defineProps<{
    nameOf: (key: string) => string;
    // Nothing for a chip that stays.
    removeLabel?: (name: string) => string;
    reorderable?: boolean;
    buttons?: boolean;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ reorder: [keys: string[]] }>();
defineSlots<{ default?: (scope: { value: string }) => unknown }>();
const instructions = useId();

const chip = (key: string, chosen: string[]) => ({
    value: key,
    chosen,
    name: nameOf(key),
    removeLabel: removeLabel?.(nameOf(key)),
    class: className,
});
</script>

<template>
    <ComboboxValue v-slot="{ value }">
        <SortableList
            v-if="reorderable"
            v-slot="{ order }"
            :keys="value as string[]"
            orientation="grid"
            class="contents"
            @reorder="(keys) => emit('reorder', keys)"
        >
            <ValueChip
                v-for="key in order"
                :key="key"
                v-bind="chip(key, value as string[])"
                :buttons="buttons"
                :instructions="instructions"
                @reorder="(keys) => emit('reorder', keys)"
            >
                <slot :value="key">{{ nameOf(key) }}</slot>
            </ValueChip>
        </SortableList>
        <template v-else>
            <ValueChip v-for="key in value as string[]" :key="key" v-bind="chip(key, value as string[])">
                <slot :value="key">{{ nameOf(key) }}</slot>
            </ValueChip>
        </template>
    </ComboboxValue>
    <SortableInstructions v-if="reorderable" :id="instructions" />
</template>
