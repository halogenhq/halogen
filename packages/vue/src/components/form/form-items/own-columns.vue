<script setup lang="ts">
import type { Component, ResponsiveCount } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import GridItems from './grid-items.vue';

const { columns } = defineProps<{ components: Component[]; columns?: ResponsiveCount; context: FormContext }>();
const own = computed(() => gridColumns(columns ?? {}));
</script>

<template>
    <GridItems :components="components" :columns="own" :context="context" />
</template>
