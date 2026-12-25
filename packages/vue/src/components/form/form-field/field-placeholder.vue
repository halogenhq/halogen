<script setup lang="ts">
import type { FieldComponent } from '@halogenhq/core';
import { FieldHeading } from '@/components/fields/field-label';
import { ControlPlaceholder } from '@/components/form/field-placeholder';
import { Field } from '@/components/ui/field';

defineProps<{ component: FieldComponent; id: string }>();
</script>

<template>
    <Field>
        <FieldHeading :id="id" :component="component" />
        <ControlPlaceholder />
    </Field>
</template>
