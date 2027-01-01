<script setup lang="ts">
import { descriptionId, titleId, type Icon, type SelectOption } from '@halogenhq/core';
import ChoiceCard from '@/components/fields/choice-card.vue';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';

defineProps<{
    id: string;
    option: SelectOption;
    description?: string;
    card?: { icon?: Icon; inline?: boolean };
    // Off by itself, where `disabled` turns off the whole group.
    unavailable: boolean;
    disabled: boolean;
    invalid: boolean;
}>();
</script>

<template>
    <ChoiceCard
        v-if="card"
        :id="id"
        :option="option"
        :description="description"
        :icon="card.icon"
        :unavailable="disabled || unavailable"
        :class="cn(card.inline && 'has-[>[data-slot=field]]:w-auto')"
    >
        <!-- The card has the ring. -->
        <RadioGroupItem
            :id="id"
            :value="option.value"
            :disabled="unavailable || undefined"
            :aria-invalid="invalid"
            :aria-labelledby="titleId(id)"
            :aria-describedby="description ? descriptionId(id) : undefined"
            class="focus-visible:ring-0"
        />
    </ChoiceCard>
    <!-- The field's data-disabled dims the option's label with its radio. -->
    <Field
        v-else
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
