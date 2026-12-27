<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { Row } from './parts';

// `index` is the row's among those that the table shows. Core's `record-row` pattern draws the focus ring on the cells,
// above the pinned ones.
const { class: className } = defineProps<{ value: string; index: number; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <Row :value="value" :index="index" :class="cn('record-row transition-none', className)">
        <template #render="{ props, children }">
            <TableRow v-bind="props"><component :is="children" /></TableRow>
        </template>
        <slot />
    </Row>
</template>
