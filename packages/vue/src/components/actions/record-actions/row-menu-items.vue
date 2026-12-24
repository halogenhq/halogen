<script setup lang="ts">
import type { ActionGroup } from '@halogenhq/core';
import { recordActionRun } from '@halogenhq/core/action-items';
import { computed } from 'vue';
import { MenuItems, type MenuTarget } from '@/components/actions/action-group-menu';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { RecordRunProps } from './run';

interface Props extends RecordRunProps {
    group: ActionGroup;
    trigger: MenuTarget['trigger'];
}

// What a menu that a table's rows share shows on the row that opened it.
const props = defineProps<Props>();
const t = useTranslator();
const shown = computed(() => recordActionRun(props, t, toast));
</script>

<template>
    <MenuItems
        :items="group.group"
        :states="shown.states"
        :running="shown.running"
        @run="(action) => shown.run(action, trigger.current)"
    />
</template>
