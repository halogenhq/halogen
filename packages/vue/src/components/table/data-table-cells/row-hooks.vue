<script setup lang="ts">
import { RenderHook } from '@/components/render-hook';
import { useRow, useRows } from './context';

// What the host's render hooks put beside a row's actions, for a place that holds the actions in a menu.
const rows = useRows();
const row = useRow();
</script>

<template>
    <div v-if="rows.hasHooks" class="flex items-center justify-end gap-2">
        <RenderHook hook="tableRecordActionsBefore" :record-key="row().key" />
        <RenderHook hook="tableRecordActionsAfter" :record-key="row().key" />
    </div>
</template>
