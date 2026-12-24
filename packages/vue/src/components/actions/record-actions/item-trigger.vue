<script setup lang="ts">
import type { Action, ActionItem, ActionView } from '@halogenhq/core';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import { ActionTrigger } from '@/components/actions/action-trigger';
import type { ActionRun } from '@/lib/use-action-key-bindings';

const {
    item,
    shown,
    view,
    inline = false,
    row,
    title,
} = defineProps<{
    item: ActionItem;
    shown: ActionRun;
    view: ActionView;
    inline?: boolean;
    // The key of the table's row that they are on, and the title of its record.
    row?: string;
    title?: string;
}>();
</script>

<template>
    <ActionGroupMenu
        v-if="'group' in item"
        :group="item"
        :states="shown.states"
        :running="shown.running"
        :inline="inline"
        :row="row"
        :title="title"
        @run="shown.run"
    />
    <ActionTrigger
        v-else-if="shown.states[item.name]"
        :action="item"
        :state="shown.states[item.name]"
        :view="view"
        :running="shown.running === item.name"
        :inline="inline"
        @run="(element) => shown.run(item as Action, element)"
    />
</template>
