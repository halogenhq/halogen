<script setup lang="ts">
import type { Component } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import { GridLayout } from '@/components/fields/grid';
import type { FormContext } from '@/components/form/form-field';
import FormItems from './items.vue';

// In a grid of their own columns, one column each.
defineProps<{ components: Component[]; columns: PerSize<number>; context: FormContext }>();
</script>

<template>
    <GridLayout :columns="columns">
        <FormItems :components="components" :columns="columns" :fallback="1" :context="context" />
    </GridLayout>
</template>
