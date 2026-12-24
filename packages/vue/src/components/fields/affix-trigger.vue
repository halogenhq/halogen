<script setup lang="ts">
import type { FormAction, RecordActionState } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { computed, mergeProps } from 'vue';
import { ActionIcon } from '@/components/actions/builtin-actions';
import { PendingLabel } from '@/components/patterns/button';
import { InputGroupButton } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';

// A disabled one stays focusable, so that its tooltip can tell why.
const { action, state, running } = defineProps<{ action: FormAction; state: RecordActionState; running: boolean }>();
const emit = defineEmits<{ run: [] }>();
const t = useTranslator();

const label = computed(() => actionLabel(action, t));
const iconOnly = computed(() => action.view === 'iconButton' || (!action.view && !!action.icon));
const tooltip = computed(() => state.tooltip ?? action.tooltip ?? (iconOnly.value ? label.value : undefined));
const button = computed(() => ({
    size: iconOnly.value ? ('icon-xs' as const) : ('xs' as const),
    'aria-label': iconOnly.value ? label.value : undefined,
    disabled: state.disabled === true || running,
    focusableWhenDisabled: true,
    'aria-busy': running || undefined,
    class: 'data-disabled:cursor-not-allowed data-disabled:opacity-50',
}));
</script>

<template>
    <Tooltip v-if="tooltip">
        <TooltipTrigger>
            <template #render="{ props }">
                <InputGroupButton v-bind="mergeProps(props, button)" @click="emit('run')">
                    <PendingLabel :pending="running">
                        <ActionIcon :action="action" />
                        <template v-if="!iconOnly">{{ label }}</template>
                    </PendingLabel>
                </InputGroupButton>
            </template>
        </TooltipTrigger>
        <TooltipContent>{{ tooltip }}</TooltipContent>
    </Tooltip>
    <InputGroupButton v-else v-bind="button" @click="emit('run')">
        <PendingLabel :pending="running">
            <ActionIcon :action="action" />
            <template v-if="!iconOnly">{{ label }}</template>
        </PendingLabel>
    </InputGroupButton>
</template>
