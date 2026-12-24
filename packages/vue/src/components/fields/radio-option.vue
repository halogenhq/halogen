<script setup lang="ts">
import { descriptionId, type SelectOption } from '@halogenhq/core';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';

defineProps<{
    id: string;
    option: SelectOption;
    description?: string;
    // Off by itself, where `disabled` turns off the whole group.
    unavailable: boolean;
    disabled: boolean;
    invalid: boolean;
}>();
</script>

<template>
    <!-- The field's data-disabled dims the option's label with its radio. -->
    <Field
        orientation="horizontal"
        :class="cn('w-auto', !description && 'choice-row')"
        :data-disabled="disabled || unavailable || undefined"
    >
        <RadioGroupItem
            :id="id"
            :value="option.value"
            :disabled="unavailable || undefined"
            :aria-invalid="invalid"
            :aria-describedby="description ? descriptionId(id) : undefined"
        />
        <FieldContent>
            <FieldLabel :for="id" class="font-normal">{{ option.label }}</FieldLabel>
            <FieldDescription v-if="description" :id="descriptionId(id)">{{ description }}</FieldDescription>
        </FieldContent>
    </Field>
</template>
