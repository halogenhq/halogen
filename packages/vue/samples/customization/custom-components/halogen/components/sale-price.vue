<script setup lang="ts">
import type { CustomFieldProps } from '@halogenhq/core';
import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/vue';
import { computed } from 'vue';

const field = defineProps<CustomFieldProps<null, string>>();
const form = useFormContext()!;
const price = useFormSelector(form, ({ values }) => Number(values.price));
const discount = computed(() =>
    price.value > 0 && field.value ? Math.round((1 - Number(field.value) / price.value) * 100) : 0,
);

function endSale() {
    field.onChange(null);
    form.set('sale_ends_at', null);
}
</script>

<template>
    <div class="flex items-center gap-2">
        <Input
            :id="field.controlId"
            inputmode="decimal"
            :value="field.value ?? ''"
            :disabled="field.disabled"
            :aria-describedby="field.describedBy"
            :aria-invalid="Boolean(field.error)"
            @blur="field.onBlur?.()"
            @value-change="field.onChange($event || null)"
        />
        <span>{{ discount }}%</span>
        <Button type="button" variant="outline" :disabled="field.disabled" @click="endSale">End sale</Button>
    </div>
</template>
