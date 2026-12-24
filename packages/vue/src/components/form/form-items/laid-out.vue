<script setup lang="ts">
import type { Component, ResponsiveCount } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { GridLayout } from '@/components/fields/grid';
import type { FormContext } from '@/components/form/form-field';
import FormItems from './items.vue';

// In the form's columns unless they have their own.
const { columns, context } = defineProps<{
    components: Component[];
    columns?: ResponsiveCount;
    context: FormContext;
    toggleRows?: boolean;
}>();
const own = computed(() => (columns && Object.keys(columns).length > 0 ? gridColumns(columns) : undefined));
</script>

<template>
    <GridLayout :columns="own ?? context.columns">
        <FormItems
            :components="components"
            :columns="own ?? context.columns"
            :fallback="own ? 1 : 'full'"
            :context="context"
            :toggle-rows="toggleRows"
        />
    </GridLayout>
</template>
