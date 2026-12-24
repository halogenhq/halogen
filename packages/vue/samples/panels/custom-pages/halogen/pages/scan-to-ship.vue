<script setup lang="ts">
import type { CustomPageProps } from '@halogenhq/core';
import type { ScanToShipProps } from '../scan-to-ship.schema';

defineOptions({
    layout: ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    }),
});

defineProps<CustomPageProps<ScanToShipProps>>();
</script>

<template>
    <ul>
        <li v-for="order in props.shipped" :key="order.number">{{ order.number }}</li>
    </ul>
</template>
