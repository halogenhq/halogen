<script lang="ts">
    import { recordTitle, recordUrl, type Action } from '@halogenhq/core';
    import { recordActionRun } from '@halogenhq/core/action-items';
    import { actionsOf } from '@halogenhq/core/action-run';
    import type { ActionScene } from '@halogenhq/conformance/scene';
    import { onMount } from 'svelte';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { HeaderActionBar, ResourceDialogs, useResourceActions } from '@/components/actions/header-actions';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { allowed } from './scene-page';

    // Clicks the trigger of `open`, as its modal opens. The page grows to hold the modal, which the document's height
    // wouldn't count, as a dialog sits over the page rather than in its flow.
    let { scene }: { scene: ActionScene } = $props();
    const t = useTranslator();
    const base = $derived(`/admin/${scene.resource.slug}`);
    const states = $derived(allowed(scene.actions));
    const title = $derived(scene.record ? recordTitle(scene.resource, scene.record) : scene.resource.navigationLabel);
    const runner = useActionRunner(() => ({
        slug: scene.resource.slug,
        resourceUrl: base,
        uploads: { resource: scene.resource.slug },
    }));
    const resourceActions = useResourceActions(() => ({ resource: scene.resource, runner }));
    let height = $state(0);

    function run(action: Action, trigger: HTMLElement | null) {
        const { actions: items, resource, record } = scene;
        if (!record) return resourceActions.run(action, trigger);
        const url = recordUrl(base, resource, record);
        recordActionRun({ items, states, resource, record, recordUrl: url, resourceUrl: base, runner }, t, toast).run(
            action,
            trigger,
        );
    }

    onMount(() => {
        const modals = new MutationObserver(() => {
            const modal = document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"]');
            if (modal) height = modal.scrollHeight;
        });
        modals.observe(document.body, { childList: true, subtree: true });
        const action = actionsOf(scene.actions).find((action) => action.name === scene.open);
        if (action) run(action, null);
        return () => modals.disconnect();
    });
</script>

{#snippet actions()}<HeaderActionBar items={scene.actions} {states} choice="auto" onRun={run} />{/snippet}

<div style:min-height={height ? `${height + 96}px` : undefined}>
    <AppLayout
        {title}
        breadcrumbs={scene.record ? [{ title: scene.resource.navigationLabel, href: base }, { title }] : undefined}
        {actions}
    >
        <ActionRunnerModal {runner} />
        <ResourceDialogs actions={resourceActions} />
    </AppLayout>
</div>
