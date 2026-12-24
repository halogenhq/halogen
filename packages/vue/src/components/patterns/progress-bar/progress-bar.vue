<script setup lang="ts">
import type { Color } from '@halogenhq/core';
import { Progress } from '@/components/ui/progress';
import { barStyle } from './bar-style';

// A task's progress in percent, or `value` toward `max`: named by `label`, and read as `valueText` where the percentage
// says too little. The bar takes its width from its class.
const { value, max, label, valueText, color } = defineProps<{
    value: number;
    max?: number;
    label: string;
    valueText?: string;
    color?: Color;
}>();
</script>

<template>
    <Progress
        :value="value"
        :max="max"
        :aria-label="label"
        :get-value-label="valueText === undefined ? undefined : () => valueText"
        :style="barStyle(color)"
    />
</template>
