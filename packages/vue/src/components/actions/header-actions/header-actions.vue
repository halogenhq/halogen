<script setup lang="ts">
import {
    listOf,
    recordUrl,
    type ActionItem,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { recordActionRun, type PrimaryChoice } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { usePanel } from '@/lib/panel-context';
import { useActionKeyBindings } from '@/lib/use-action-key-bindings';
import DockedActionBar from './docked-action-bar.vue';

// The page's address may name an action's modal as a deep link.
const {
    resource,
    record,
    actions,
    states: given,
    choice,
} = defineProps<{
    resource: Resource;
    record: ResourceRecord;
    // Such as the edit page's Delete.
    actions: ActionItem[];
    // By the action's name.
    states: Record<string, RecordActionState>;
    choice: PrimaryChoice;
}>();
defineSlots<{ controls?: () => unknown }>();

const panel = usePanel();
const page = usePage();
const t = useTranslator();
const base = computed(() => `${panel.value.path}/${resource.slug}`);
const runner = useActionRunner(() => ({
    slug: resource.slug,
    resourceUrl: base.value,
    deepLinks: actions,
    uploads: { resource: resource.slug },
}));
const shown = computed(() =>
    recordActionRun(
        {
            items: actions,
            states: given,
            resource,
            record,
            recordUrl: recordUrl(base.value, resource, record),
            list: listOf(page.url),
            resourceUrl: base.value,
            runner: { run: runner.run, running: runner.running.value },
        },
        t,
        toast,
    ),
);
useActionKeyBindings(() => actionsOf(actions), shown);
</script>

<template>
    <DockedActionBar
        :items="actions"
        :states="shown.states"
        :running="shown.running"
        :choice="choice"
        @run="(action, trigger) => shown.run(action, trigger)"
    >
        <template v-if="$slots.controls" #controls><slot name="controls" /></template>
    </DockedActionBar>
    <component :is="runner.modal" />
</template>
