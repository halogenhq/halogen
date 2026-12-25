<script setup lang="ts">
import { errorId, type Checkbox } from '@halogenhq/core';
import { hasHelperText, hasHint } from '@halogenhq/core/form-control';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';

// Only an `accepted` checkbox is required in the browser: a required one may still be left unchecked, since `false` is
// a value.
defineProps<ControlProps<Checkbox>>();
const emit = defineEmits<ControlEmits>();
</script>

<template>
    <Field
        orientation="horizontal"
        :class="cn(!hasHelperText(component) && !hasHint(component) && !error && 'choice-row')"
        :data-invalid="!!error"
        :data-disabled="disabled || undefined"
    >
        <CheckboxControl
            :id="id"
            :name="component.name"
            :checked="value === true"
            :required="component.accepted"
            :disabled="disabled"
            :aria-invalid="!!error"
            :aria-describedby="ariaDescribedBy"
            @checked-change="(on) => emit('change', on === true)"
            @blur="emit('blur')"
        />
        <FieldContent>
            <FieldHeading :id="id" :component="component" />
            <FieldHelperText :id="id" :component="component" :value="value" />
            <FieldError :id="errorId(id)">{{ error }}</FieldError>
        </FieldContent>
    </Field>
</template>
