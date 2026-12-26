<script setup lang="ts">
import type { CustomWidgetProps } from '@halogenhq/core';
import { ActionButton, Section, StatusBadge } from '@halogenhq/vue';

type LowStockData = { products: { name: string; units: number }[] };

defineProps<CustomWidgetProps<LowStockData>>();
</script>

<template>
    <Section title="Low stock">
        <template #actions><ActionButton view="link">Order more</ActionButton></template>
        <ul>
            <li v-for="{ name, units } in props.products" :key="name">
                {{ name }} <StatusBadge color="warning">{{ units }}</StatusBadge>
            </li>
        </ul>
    </Section>
</template>
