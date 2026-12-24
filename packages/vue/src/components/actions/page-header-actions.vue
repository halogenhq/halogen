<script setup lang="ts">
import { resolveUrl, type Action, type ActionItem, type RecordActionState } from '@halogenhq/core';
import { linkedOnNone } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { DockedActionBar } from '@/components/actions/header-actions';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { useActionKeyBindings } from '@/lib/use-action-key-bindings';
import { useActionLink } from '@/lib/use-action-link';

// A page's actions run on no record, at the page's own URL, whatever draws its content. On a phone they dock as a
// record's do.
const { actions: items, states } = defineProps<{
    actions: ActionItem[];
    states: Record<string, RecordActionState>;
}>();
defineSlots<{ controls?: () => unknown }>();

const page = usePage();
const panel = usePanel();
const url = computed(() => resolveUrl(page.url).pathname);
const slug = computed(() => url.value.slice(panel.value.path.length + 1));
const runner = useActionRunner(() => ({
    slug: slug.value,
    resourceUrl: url.value,
    uploads: { page: slug.value },
}));
const actions = computed(() => actionsOf(items));
const endpoint = (action: Action) => `${url.value}/actions/${encodeURIComponent(action.name)}`;
const run = (action: Action, trigger: HTMLElement | null) => {
    const denial = states[action.name]?.authorizationNotification;
    if (denial) return void toast({ status: 'danger', title: denial });
    runner.run(action, endpoint(action), trigger);
};
const running = computed(() => actions.value.find((action) => runner.running.value === endpoint(action))?.name);
useActionKeyBindings(actions, () => ({ states, run, running: running.value }));
useActionLink((link) => {
    const action = linkedOnNone(link, actions.value, states);
    if (action) run(action, null);
    return action !== undefined;
});
</script>

<template>
    <DockedActionBar :items="items" :states="states" :running="running" choice="auto" @run="run">
        <template v-if="$slots.controls" #controls><slot name="controls" /></template>
    </DockedActionBar>
    <component :is="runner.modal" />
</template>
