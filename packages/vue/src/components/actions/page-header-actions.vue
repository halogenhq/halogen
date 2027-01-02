<script setup lang="ts">
import type { ActionItem, ActionRecord, RecordActionState } from '@halogenhq/core';
import { pageRecord } from '@halogenhq/core/action-items';
import { HeaderActions } from '@/components/actions/header-actions';
import RecordLessActions from '@/components/actions/record-less-actions.vue';

// The actions of a page's header, which run on the record of a record page.
defineProps<{
    actions: ActionItem[];
    states: Record<string, RecordActionState>;
    record?: ActionRecord;
}>();
defineSlots<{ controls?: () => unknown }>();
</script>

<template>
    <HeaderActions v-if="record" v-bind="pageRecord(record)" :actions="actions" :states="states" choice="auto">
        <template v-if="$slots.controls" #controls><slot name="controls" /></template>
    </HeaderActions>
    <RecordLessActions v-else :actions="actions" :states="states">
        <template v-if="$slots.controls" #controls><slot name="controls" /></template>
    </RecordLessActions>
</template>
