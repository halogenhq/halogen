<script setup lang="ts">
import { errorId, type TimePicker } from '@halogenhq/core';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import TimeControl from '@/components/fields/time-control.vue';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';

// No time zone shifts a time of day. The store keeps the record's own value until the user changes the input, so that
// saving another field keeps its seconds.
const { component, value } = defineProps<ControlProps<TimePicker>>();
const emit = defineEmits<ControlEmits>();

const digits = computed(() => (component.withoutSeconds ? 5 : 8));
const time = computed(() => (typeof value === 'string' && value !== '' ? value : null));
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <Input
            v-if="component.native"
            :id="id"
            :name="component.name"
            type="time"
            :step="component.withoutSeconds ? 60 : 1"
            :min="component.minTime?.slice(0, digits)"
            :max="component.maxTime?.slice(0, digits)"
            :value="time?.slice(0, digits) ?? ''"
            :required="component.required"
            :disabled="disabled"
            :read-only="component.readOnly ?? undefined"
            :aria-invalid="!!error"
            :aria-describedby="ariaDescribedBy"
            class="w-fit dark:scheme-dark"
            @value-change="(next) => emit('change', next === '' ? null : next)"
            @blur="emit('blur')"
        />
        <TimeControl
            v-else
            :id="id"
            :component="component"
            :label="component.label"
            :value="time"
            :described-by="ariaDescribedBy"
            :invalid="!!error"
            :disabled="disabled"
            @change="(next) => emit('change', next)"
            @blur="emit('blur')"
        />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
