<script setup lang="ts">
import type { CustomColumnProps } from '@halogenhq/core';
import { computed } from 'vue';
import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

const { column, value } = defineProps<CustomColumnProps<StockLevelProps, StockLevelValue>>();
const units = computed(() => value ?? 0);
</script>

<template>
    <meter
        :aria-label="`${units} units`"
        :value="units"
        :max="column.props.fullAt"
        :low="column.props.reorderAt"
        :optimum="column.props.fullAt"
    />
</template>
