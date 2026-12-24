<script setup lang="ts">
import { Field, FieldLabel } from '@/components/ui/field';
import { RadioGroupItem } from '@/components/ui/radio-group';

const { id, value, label } = defineProps<{ id: string; value: string; label: string }>();
</script>

<template>
    <Field orientation="horizontal" class="w-auto">
        <RadioGroupItem :id="id" :value="value" />
        <FieldLabel :for="id" class="font-normal">{{ label }}</FieldLabel>
    </Field>
</template>
