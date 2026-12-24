<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import RadioChoice from './radio-choice.vue';
import { toggled } from './toggled';

// What a credential covers: all of it, or those that the user picks.
const {
    id,
    legend,
    all,
    some,
    options,
    disabled,
    error,
    class: className,
} = defineProps<{
    id: string;
    legend: string;
    all: string;
    some: string;
    options: { value: string; label: string }[];
    disabled?: boolean;
    error?: string;
    class?: HTMLAttributes['class'];
}>();
// `null` for all of them.
const chosen = defineModel<string[] | null>('chosen', { required: true });
</script>

<template>
    <FieldSet :data-invalid="!!error" class="pointer-coarse:has-[>[data-slot=radio-group]]:gap-6">
        <FieldLegend :id="id" variant="label">{{ legend }}</FieldLegend>
        <RadioGroup
            :value="chosen ? 'chosen' : 'all'"
            :aria-labelledby="id"
            :disabled="disabled"
            class="pointer-coarse:gap-6"
            @value-change="(value) => (chosen = value === 'chosen' ? [] : null)"
        >
            <RadioChoice :id="`${id}-all`" value="all" :label="all" />
            <RadioChoice :id="`${id}-chosen`" value="chosen" :label="some" />
        </RadioGroup>
        <div
            v-if="chosen"
            :class="cn('flex flex-col gap-2 ps-6 pointer-coarse:gap-6', className)"
            role="group"
            :aria-labelledby="`${id}-chosen`"
        >
            <Field v-for="option in options" :key="option.value" orientation="horizontal">
                <Checkbox
                    :id="`${id}-option-${option.value}`"
                    :checked="chosen.includes(option.value)"
                    :disabled="disabled"
                    @checked-change="(on) => (chosen = toggled(chosen ?? [], option.value, on === true))"
                />
                <FieldLabel :for="`${id}-option-${option.value}`" class="font-normal">{{ option.label }}</FieldLabel>
            </Field>
        </div>
        <FieldError>{{ error }}</FieldError>
    </FieldSet>
</template>
