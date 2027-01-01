<script setup lang="ts">
import type { Action, ActionItem, RecordActionState, Resource } from '@halogenhq/core';
import { linkedOnNone, type PrimaryChoice } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { computed, type HTMLAttributes } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { useHeaderKeyBindings } from '@/lib/use-action-key-bindings';
import { useActionLink } from '@/lib/use-action-link';
import HeaderActionBar from './header-action-bar.vue';
import { useResourceActions } from './resource-actions';

// An action that the policy denies with `authorizationNotification` shows the denial as a toast, and doesn't run.
const {
    resource,
    actions,
    states,
    choice = 'auto',
    deepLinks = false,
    class: className,
} = defineProps<{
    resource: Resource;
    // They run on no record.
    actions: ActionItem[];
    // The page doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    // Without the `primary` slot.
    choice?: PrimaryChoice;
    // Whether the page's address may name one of the actions.
    deepLinks?: boolean;
    class?: HTMLAttributes['class'];
}>();
defineSlots<{
    // Such as the list's New button.
    primary?: () => unknown;
}>();

const panel = usePanel();
const runner = useActionRunner(() => ({
    slug: resource.slug,
    resourceUrl: `${panel.value.path}/${resource.slug}`,
    uploads: { resource: resource.slug },
}));
const resourceActions = useResourceActions(
    () => resource,
    () => ({ run: runner.run, running: runner.running.value }),
);
const flat = computed(() => actionsOf(actions));
const running = computed(() => flat.value.find(resourceActions.isRunning)?.name);
const run = (action: Action, trigger: HTMLElement | null) => {
    const denial = states[action.name]?.authorizationNotification;
    if (denial) return void toast({ status: 'danger', title: denial });
    resourceActions.run(action, trigger);
};
// An empty list offers some of its header's again, which stay out.
useHeaderKeyBindings(
    () => (deepLinks ? flat.value : []),
    () => ({ states, run, running: running.value }),
);
useActionLink((link) => {
    const action = deepLinks && linkedOnNone(link, flat.value, states);
    if (action) run(action, null);
    return Boolean(action);
});
</script>

<template>
    <HeaderActionBar
        :items="actions"
        :states="states"
        :running="running"
        :choice="$slots.primary ? 'none' : choice"
        :class="className"
        @run="run"
    >
        <template v-if="$slots.primary" #primary><slot name="primary" /></template>
    </HeaderActionBar>
    <component :is="runner.modal" />
    <component :is="resourceActions.dialog" />
</template>
