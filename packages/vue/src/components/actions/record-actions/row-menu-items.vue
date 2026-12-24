<script setup lang="ts">
import type { ActionGroup } from '@halogenhq/core';
import { computed } from 'vue';
import { MenuItems, type MenuTarget } from '@/components/actions/action-group-menu';
import { useTranslator } from '@/lib/i18n';
import { recordActionRun, type RecordRunProps } from './run';

interface Props extends RecordRunProps {
    group: ActionGroup;
    trigger: MenuTarget['trigger'];
}

// What a menu that a table's rows share shows on the row that opened it.
const props = defineProps<Props>();
const t = useTranslator();
const shown = computed(() => recordActionRun(props, t));
</script>

<template>
    <MenuItems
        :items="group.group"
        :states="shown.states"
        :running="shown.running"
        @run="(action) => shown.run(action, trigger.current)"
    />
</template>
