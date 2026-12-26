<script setup lang="ts">
import { builtinName, type Action, type ActionItem } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { computed } from 'vue';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActionBar } from '@/components/actions/header-actions';
import { useTranslator } from '@/lib/i18n';

const { items, running, modelLabel, headed } = defineProps<{
    items: ActionItem[];
    running?: string;
    modelLabel: string;
    // Whether the actions share the row of the manager's heading, rather than its table's toolbar.
    headed: boolean;
}>();
const emit = defineEmits<{ run: [action: Action, trigger: HTMLElement | null] }>();

const t = useTranslator();
const create = computed(() =>
    items.find((item): item is Action => !('group' in item) && builtinName(item) === 'create'),
);
const rest = computed(() => items.filter((item) => item !== create.value));
const states = computed(() => Object.fromEntries(actionsOf(items).map((action) => [action.name, {}])));
// Under a record, the page's own action is the filled one.
const primary = computed(
    (): Action | undefined =>
        create.value && {
            ...create.value,
            size: create.value.size ?? 'md',
            color: create.value.color ?? (headed ? undefined : 'primary'),
            outlined: create.value.outlined ?? headed,
        },
);
</script>

<template>
    <HeaderActionBar
        :items="rest"
        :states="states"
        :running="running"
        choice="none"
        :label="t('table.actions.label')"
        :class="
            headed && create
                ? 'max-sm:basis-full sm:flex-1 sm:justify-end'
                : 'min-w-9 flex-1 justify-end pointer-coarse:min-w-11'
        "
        @run="(action, trigger) => emit('run', action, trigger)"
    >
        <template v-if="primary" #primary>
            <ActionTrigger
                :action="primary"
                :state="{}"
                view="button"
                :running="false"
                :model-label="modelLabel"
                @run="(trigger) => emit('run', create!, trigger)"
            />
        </template>
    </HeaderActionBar>
</template>
