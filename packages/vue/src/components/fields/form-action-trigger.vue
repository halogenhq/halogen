<script lang="ts">
export type Place = 'hint' | 'affix' | 'row';
</script>

<script setup lang="ts">
import type { FormAction, FormStore, RecordActionState } from '@halogenhq/core';
import { computed, ref } from 'vue';
import ActionTrigger from '@/components/actions/action-trigger.vue';
import AffixTrigger from '@/components/fields/affix-trigger.vue';
import ConfirmationDialog from '@/components/fields/confirmation-dialog.vue';
import { toast } from '@/lib/toast';
import { useFormSelector } from '@/lib/use-form-store';

// While an action runs on the server, its trigger spins and the others wait.
const { action, state, store } = defineProps<{
    action: FormAction;
    state: RecordActionState;
    store: FormStore;
    place: Place;
}>();

const confirming = ref(false);
const runningAction = useFormSelector(store, (form) => form.runningAction);
const running = computed(() => runningAction.value === action.name);
const waiting = computed(() => ({
    ...state,
    disabled: state.disabled || (runningAction.value !== null && !running.value),
}));

function run() {
    if (state.authorizationNotification) void toast({ status: 'danger', title: state.authorizationNotification });
    else if (action.requiresConfirmation) confirming.value = true;
    else store.runAction(action);
}

function confirm() {
    confirming.value = false;
    store.runAction(action);
}
</script>

<template>
    <AffixTrigger v-if="place === 'affix'" :action="action" :state="waiting" :running="running" @run="run" />
    <ActionTrigger
        v-else
        :action="action"
        :state="waiting"
        :view="place === 'hint' ? 'link' : 'button'"
        :hint="place === 'hint'"
        :running="running"
        @run="run"
    />
    <ConfirmationDialog
        v-if="action.requiresConfirmation"
        v-model:open="confirming"
        :action="action"
        @confirm="confirm"
    />
</template>
