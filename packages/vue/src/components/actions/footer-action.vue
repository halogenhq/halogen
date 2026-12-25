<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { ActionIcon } from '@/components/actions/builtin-actions';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

const { action, disabled, reason } = defineProps<{
    action: Action;
    disabled: boolean;
    // Why the record disables it.
    reason?: string;
}>();
const emit = defineEmits<{ run: [trigger: HTMLElement] }>();
const t = useTranslator();
</script>

<template>
    <DisabledTrigger v-if="reason !== undefined" :button="{ type: 'button', size: 'md' }" :reason="reason">
        <ActionIcon :action="action" labelled />{{ actionLabel(action, t) }}
    </DisabledTrigger>
    <Button
        v-else
        type="button"
        variant="outline"
        :disabled="disabled"
        @click="(event: MouseEvent) => emit('run', event.currentTarget as HTMLElement)"
    >
        <ActionIcon :action="action" labelled />{{ actionLabel(action, t) }}
    </Button>
</template>
