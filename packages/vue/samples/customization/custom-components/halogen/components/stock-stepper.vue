<script setup lang="ts">
import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/vue';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

const field = defineProps<CustomFieldProps<StockStepperProps, StockStepperValue>>();

function change(event: Event) {
    const { valueAsNumber } = event.currentTarget as HTMLInputElement;
    field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber);
}
</script>

<template>
    <Input
        :id="field.controlId"
        type="number"
        :step="field.props.step"
        :value="String(field.value ?? '')"
        :disabled="field.disabled"
        :aria-describedby="field.describedBy"
        :aria-invalid="Boolean(field.error)"
        @blur="field.onBlur?.()"
        @input="change"
    />
</template>
