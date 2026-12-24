<script setup lang="ts">
import { errorId, type Toggle } from '@halogenhq/core';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { ToggleSwitch } from '@/components/fields/toggle';
import { Field, FieldContent, FieldError } from '@/components/ui/field';

// A switch with its label beside it, or above it when `inline` is `false`.
const { component, value, id, ariaDescribedBy, error, disabled } = defineProps<ControlProps<Toggle>>();
const emit = defineEmits<ControlEmits>();

const inline = computed(() => component.inline ?? true);
const control = computed(() => ({
    id,
    name: component.name,
    checked: value === true,
    required: component.accepted,
    disabled,
    onIcon: component.onIcon,
    offIcon: component.offIcon,
    onColor: component.onColor,
    offColor: component.offColor,
    'aria-invalid': !!error,
    'aria-describedby': ariaDescribedBy,
}));
</script>

<template>
    <Field
        :orientation="inline ? 'horizontal' : 'vertical'"
        :data-invalid="!!error"
        :data-disabled="disabled || undefined"
    >
        <template v-if="inline">
            <ToggleSwitch v-bind="control" @checked-change="(on: boolean) => emit('change', on)" @blur="emit('blur')" />
            <FieldContent>
                <FieldHeading :id="id" :component="component" />
                <FieldHelperText :id="id" :component="component" :value="value" />
                <FieldError :id="errorId(id)">{{ error }}</FieldError>
            </FieldContent>
        </template>
        <template v-else>
            <FieldHeading :id="id" :component="component" />
            <ToggleSwitch v-bind="control" @checked-change="(on: boolean) => emit('change', on)" @blur="emit('blur')" />
            <FieldHelperText :id="id" :component="component" :value="value" />
            <FieldError :id="errorId(id)">{{ error }}</FieldError>
        </template>
    </Field>
</template>
