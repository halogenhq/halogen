<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { sectionKey } from '@halogenhq/core/action-run';
import { provide, useTemplateRef } from 'vue';
import { ActionTrigger, PopupContainer } from '@/components/actions/action-trigger';
import { ButtonGroup } from '@/components/ui/button-group';
import ActionGroupMenu from './action-group-menu.vue';
import type { ActionGroupMenuProps } from './context';

// Each section is a menu of its own at the row's end. The tooltips and menus render beside the row, so that its corners
// stay its first and last buttons'.
const { group, states, running, bulk = false, inline = false, row, title } = defineProps<ActionGroupMenuProps>();
const emit = defineEmits<{ run: [action: Action, trigger: HTMLElement | null] }>();
const container = useTemplateRef('container');
provide(PopupContainer, () => container.value);
</script>

<template>
    <ButtonGroup>
        <template v-for="item in group.group" :key="'group' in item ? sectionKey(item) : item.name">
            <ActionGroupMenu
                v-if="'group' in item"
                :group="item"
                :states="states"
                :running="running"
                :bulk="bulk"
                joined
                :inline="inline"
                :row="row"
                :title="title"
                @run="(action, trigger) => emit('run', action, trigger)"
            />
            <ActionTrigger
                v-else-if="states[item.name]"
                :action="{ outlined: group.outlined, size: group.size, ...item }"
                :state="states[item.name]"
                view="button"
                :running="running === item.name"
                :bulk="bulk"
                joined
                :inline="inline"
                @run="(trigger) => emit('run', item, trigger)"
            />
        </template>
    </ButtonGroup>
    <span ref="container" class="contents" />
</template>
