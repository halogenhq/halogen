<script setup lang="ts">
import { errorId, type FieldBase } from '@halogenhq/core';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { FieldValue } from '@/components/fields/props';
import { Field, FieldError, FieldSet } from '@/components/ui/field';

// What a field draws around a control whose code loads on its own, so that its words and its error keep their place as
// the control arrives. `labelInside` says that the control draws the label in its box, and `group` that a legend names
// the control under the id `<id>-legend`.
defineProps<{
    component: FieldBase;
    id: string;
    value: FieldValue;
    error?: string;
    disabled?: boolean;
    labelInside?: boolean;
    group?: boolean;
}>();
</script>

<template>
    <!-- A fieldset is at least as wide as its content, so without `min-w-0` a joined row of buttons would widen the field
    past its column rather than part. -->
    <FieldSet v-if="group" :data-invalid="!!error" class="min-w-0">
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <slot />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
    <Field v-else :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading v-if="!labelInside" :id="id" :component="component" />
        <slot />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
