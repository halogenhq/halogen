<script setup lang="ts">
import type { FormStore } from '@halogenhq/core';
import { ExtraActions, ItemActions } from '@/components/fields/item-list';
import type { RowProps } from './row';

defineProps<{ row: RowProps; item: FormStore; heading: string }>();
</script>

<template>
    <ExtraActions v-if="row.component.extraItemActions" :actions="row.component.extraItemActions" :item="item" />
    <ItemActions
        :index="row.index"
        :count="row.count"
        :heading="heading"
        :can="row.can"
        :confirm="!!row.component.requiresDeleteConfirmation"
        @move="(to) => row.edit.move(row.index, to)"
        @clone="row.clone(row.index)"
        @remove="row.edit.remove(row.index, heading)"
    />
</template>
