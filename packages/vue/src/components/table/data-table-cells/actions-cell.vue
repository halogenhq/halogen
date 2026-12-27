<script setup lang="ts">
import { RowActions } from '@/components/actions/record-actions';
import { RenderHook } from '@/components/render-hook';
import { inject } from 'vue';
import { ROW_MOVES, useRow, useRows } from './context';

// `inline` on a card's first line, which its triggers keep to, and `primary` and `menu` where a card holds them apart.
const { place } = defineProps<{ place?: 'inline' | 'primary' | 'menu' }>();
const rows = useRows();
const row = useRow();
const moves = inject(ROW_MOVES, undefined);
</script>

<template>
    <component :is="moves" v-if="moves" :row="row()" />
    <div v-else-if="rows.hasHooks && place !== 'primary'" class="flex items-center justify-end gap-2">
        <RenderHook hook="tableRecordActionsBefore" :record-key="row().key" />
        <RowActions
            v-bind="rows.actionsOf(row())"
            view="link"
            :slots="rows.slots"
            :reserved="rows.reserved"
            :inline="place === 'inline'"
            :only="place === 'menu' ? place : undefined"
        />
        <RenderHook hook="tableRecordActionsAfter" :record-key="row().key" />
    </div>
    <RowActions
        v-else
        v-bind="rows.actionsOf(row())"
        view="link"
        :slots="rows.slots"
        :reserved="rows.reserved"
        :inline="place === 'inline'"
        :only="place === 'primary' || place === 'menu' ? place : undefined"
    />
</template>
