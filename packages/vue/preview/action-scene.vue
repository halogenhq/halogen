<script setup lang="ts">
import { recordTitle, recordUrl, type Action } from '@halogenhq/core';
import { recordActionRun } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { allowed, type ActionScene } from '@halogenhq/conformance/scene';
import { computed, h, onBeforeUnmount, onMounted, ref } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { HeaderActionBar, useResourceActions } from '@/components/actions/header-actions';
import AppLayout from '@/layouts/app-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// Clicks the trigger of `open`, as its modal opens. The page grows to hold the modal, which the document's height
// wouldn't count, as a dialog sits over the page rather than in its flow.
const { scene } = defineProps<{ scene: ActionScene }>();
const t = useTranslator();
const base = computed(() => `/admin/${scene.resource.slug}`);
const states = computed(() => allowed(scene.actions));
const runner = useActionRunner(() => ({
    slug: scene.resource.slug,
    resourceUrl: base.value,
    uploads: { resource: scene.resource.slug },
}));
const running = computed(() => ({ run: runner.run, running: runner.running.value }));
const resourceActions = useResourceActions(() => scene.resource, running);

function run(action: Action, trigger: HTMLElement | null) {
    const { actions, resource, record } = scene;
    if (!record) return resourceActions.run(action, trigger);
    const shared = {
        items: actions,
        states: states.value,
        resource,
        record,
        resourceUrl: base.value,
    };
    const url = recordUrl(base.value, resource, record);
    recordActionRun({ ...shared, recordUrl: url, runner: running.value }, t, toast).run(action, trigger);
}

const layout = computed(() => {
    const { actions, resource, record } = scene;
    const title = record ? recordTitle(resource, record) : resource.navigationLabel;
    return {
        title,
        breadcrumbs: record ? [{ title: resource.navigationLabel, href: base.value }, { title }] : undefined,
        actions: h(HeaderActionBar, {
            items: actions,
            states: states.value,
            choice: 'auto',
            onRun: run,
        }),
    };
});

const height = ref(0);
const modals = new MutationObserver(() => {
    const modal = document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"]');
    if (modal) height.value = modal.scrollHeight;
});
onMounted(() => {
    modals.observe(document.body, { childList: true, subtree: true });
    const action = actionsOf(scene.actions).find((action) => action.name === scene.open);
    if (action) run(action, null);
});
onBeforeUnmount(() => modals.disconnect());
</script>

<template>
    <div :style="{ minHeight: height ? `${height + 96}px` : undefined }">
        <AppLayout v-bind="layout">
            <component :is="runner.modal" />
            <component :is="resourceActions.dialog" />
        </AppLayout>
    </div>
</template>
