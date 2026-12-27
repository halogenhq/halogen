<script setup lang="ts">
import type { FormStore } from '@halogenhq/core';
import { ExtraActions, ItemActions } from '@/components/fields/item-list';
import type { RowProps } from './row';

defineProps<{ row: RowProps; item: FormStore; heading: string }>();
</script>

<template>
    <ExtraActions v-if="row.component.extraItemActions" :actions="row.component.extraItemActions" :item="item" />
    <ItemActions
        :item-key="row.itemKey"
        :heading="heading"
        :can="row.can"
        :in-table="!!row.component.table?.length"
        :confirm="!!row.component.requiresDeleteConfirmation"
        @clone="row.clone(row.index)"
        @remove="row.edit.remove(row.index, heading)"
    />
</template>
