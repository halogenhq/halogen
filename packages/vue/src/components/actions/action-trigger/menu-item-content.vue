<script setup lang="ts">
import type { Action, RecordActionState } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { ActionIcon } from '@/components/actions/builtin-actions';
import Spinner from '@/components/patterns/spinner.vue';
import { useTranslator } from '@/lib/i18n';
import LoadedMenuBadge from './loaded-menu-badge.vue';
import MenuBadge from './menu-badge.vue';

const { action, state, running, bulk } = defineProps<{
    action: Action;
    state: RecordActionState;
    running: boolean;
    bulk: boolean;
}>();
const t = useTranslator();
</script>

<template>
    <Spinner v-if="running" />
    <ActionIcon v-else :action="action" />
    <span class="flex flex-col"
        >{{ actionLabel(action, t, bulk)
        }}<span v-if="state.disabled && state.tooltip" class="text-xs text-muted-foreground">{{
            state.tooltip
        }}</span></span
    >
    <LoadedMenuBadge v-if="action.countBadge" :action="action" />
    <MenuBadge v-else-if="action.badge" :badge="action.badge" />
</template>
