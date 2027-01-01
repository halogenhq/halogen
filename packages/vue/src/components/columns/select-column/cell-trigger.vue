<script setup lang="ts">
import type { Color } from '@halogenhq/core';
import { useId } from 'vue';
import CellButton from './cell-button.vue';
import Swatch from './swatch.vue';
import { ComboboxTrigger } from '@/components/ui/combobox';

// The column and its current choice name the button, as a filter's name its own, so speech input finds it by either.
const { label, value, swatch, invalid } = defineProps<{
    label: string;
    value: string;
    swatch: Color | undefined;
    invalid: boolean;
}>();

const id = useId();
</script>

<template>
    <ComboboxTrigger :aria-labelledby="`${id}-column ${id}-value`" :aria-invalid="invalid">
        <template #render="{ props, children }">
            <CellButton v-bind="props"><component :is="children" /></CellButton>
        </template>
        <span :id="`${id}-column`" class="sr-only">{{ label }}</span>
        <span class="flex min-w-0 items-center gap-1.5">
            <Swatch :color="swatch" />
            <span :id="`${id}-value`" class="truncate">{{ value }}</span>
        </span>
    </ComboboxTrigger>
</template>
