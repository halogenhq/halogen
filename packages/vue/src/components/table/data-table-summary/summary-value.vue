<script setup lang="ts">
import type { Column, IconColumn } from '@halogenhq/core';
import type { SummaryText } from '@halogenhq/core/table';
import { computed } from 'vue';
import { IconValue } from '@/components/columns/icon-column';

// A count of an icon column's icons shows each value's icon beside its count, each icon named by its value's label.
const { column, text } = defineProps<{ column: Column; text: SummaryText }>();
const format = computed(() => ({ ...(column as IconColumn), size: 'sm' as const, iconOnly: true }));
</script>

<template>
    <template v-if="!text.icons">{{ text.value }}</template>
    <span v-else class="inline-flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <!-- The count sets the baseline, which its icon would set at its own foot. -->
        <span v-for="(icon, index) in text.icons" :key="index" class="inline-flex items-baseline gap-1">
            <span class="inline-flex self-center"><IconValue :format="format" :value="icon.value" /></span>
            <span>{{ icon.count }}</span>
        </span>
    </span>
</template>
