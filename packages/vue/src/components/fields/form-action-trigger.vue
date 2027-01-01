<script lang="ts">
export type Place = 'hint' | 'affix' | 'row';
</script>

<script setup lang="ts">
import { resetFailedParts, type FormAction, type FormStore, type RecordActionState } from '@halogenhq/core';
import { hasForm } from '@halogenhq/core/action-run';
import { computed, ref, shallowRef } from 'vue';
import { ActionModal } from '@/components/actions/action-modal';
import { ActionTrigger } from '@/components/actions/action-trigger';
import AffixTrigger from '@/components/fields/affix-trigger.vue';
import ConfirmationDialog from '@/components/fields/confirmation-dialog.vue';
import { InCard } from '@/components/patterns/section';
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
const modal = shallowRef<{ trigger: HTMLElement; opening: number } | null>(null);
const modalOpen = ref(false);
const finalFocus = () => (modal.value?.trigger.isConnected ? modal.value.trigger : null);
const runningAction = useFormSelector(store, (form) => form.runningAction);
const running = computed(() => runningAction.value === action.name);
const waiting = computed(() => ({
    ...state,
    disabled: state.disabled || (runningAction.value !== null && !running.value),
}));

function run(trigger: HTMLElement) {
    if (state.authorizationNotification) void toast({ status: 'danger', title: state.authorizationNotification });
    else if (hasForm(action)) {
        resetFailedParts();
        modal.value = { trigger, opening: (modal.value?.opening ?? 0) + 1 };
        modalOpen.value = true;
    } else if (action.requiresConfirmation) confirming.value = true;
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
    <InCard v-if="modal" :value="false">
        <ActionModal
            :key="modal.opening"
            v-model:open="modalOpen"
            :action="action"
            url=""
            :name="action.name"
            resource-url=""
            slug=""
            :options="{ form: store }"
            :final-focus="finalFocus"
            @closed="modal = null"
        />
    </InCard>
    <ConfirmationDialog
        v-if="action.requiresConfirmation && !hasForm(action)"
        v-model:open="confirming"
        :action="action"
        @confirm="confirm"
    />
</template>
