<script setup lang="ts">
import type { Color } from '@halogenhq/core';
import { useId } from 'vue';
import CellButton from './cell-button.vue';
import Swatch from './swatch.vue';
import { ComboboxTrigger } from '@/components/ui/combobox';

// The column names the button. Its current choice describes it, so a change of value doesn't rename the control.
const { label, value, swatch, invalid } = defineProps<{
    label: string;
    value: string;
    swatch: Color | undefined;
    invalid: boolean;
}>();

const valueId = useId();
</script>

<template>
    <ComboboxTrigger :aria-describedby="valueId" :aria-invalid="invalid">
        <template #render="{ props, children }">
            <CellButton v-bind="props"><component :is="children" /></CellButton>
        </template>
        <span class="sr-only">{{ label }}</span>
        <span class="flex min-w-0 items-center gap-1.5">
            <Swatch :color="swatch" />
            <span :id="valueId" aria-hidden="true" class="truncate">{{ value }}</span>
        </span>
    </ComboboxTrigger>
</template>
