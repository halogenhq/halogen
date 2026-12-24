<script setup lang="ts">
import type { FieldComponent } from '@halogenhq/core';
import { FieldHeading, useLabelInside } from '@/components/fields/field-label';
import { ControlPlaceholder, LabelledPlaceholder } from '@/components/form/field-placeholder';
import { Field } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';

const { component } = defineProps<{ component: FieldComponent; id: string }>();
const labelInside = useLabelInside(() => component);
</script>

<template>
    <Field v-if="labelInside && (component.component === 'Select' || component.component === 'DateTimePicker')">
        <LabelledPlaceholder :label="component.label" />
    </Field>
    <Field v-else>
        <FieldHeading :id="id" :component="component" />
        <!-- As tall as the textarea's rows, which size the field until its content does. -->
        <Skeleton
            v-if="component.component === 'Textarea'"
            aria-hidden="true"
            class="rounded-lg text-base md:text-sm"
            :style="{ height: `calc(${component.rows ?? 4}lh + 1rem + 2px)` }"
        />
        <ControlPlaceholder v-else />
    </Field>
</template>
