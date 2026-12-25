<script lang="ts">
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
    import { usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useActionKeyBindings } from '@/lib/use-action-key-bindings.svelte';
    import DockedActionBar from './docked-action-bar.svelte';

    // The page's address may name an action's modal as a deep link.
    let {
        resource,
        record,
        actions,
        states,
        choice,
        controls,
    }: {
        resource: Resource;
        record: ResourceRecord;
        // Such as the edit page's Delete.
        actions: ActionItem[];
        // By the action's name.
        states: Record<string, RecordActionState>;
        choice: PrimaryChoice;
        controls?: Snippet;
    } = $props();
    const panel = usePanel();
    const page = usePage();
    const t = useTranslator();
    const base = $derived(`${panel.current.path}/${resource.slug}`);
    const runner = useActionRunner(() => ({
        slug: resource.slug,
        resourceUrl: base,
        deepLinks: actions,
        uploads: { resource: resource.slug },
    }));
    const shown = $derived(
        recordActionRun(
            {
                items: actions,
                states,
                resource,
                record,
                recordUrl: recordUrl(base, resource, record),
                list: listOf(page.url),
                resourceUrl: base,
                runner,
            },
            t,
            toast,
        ),
    );
    useActionKeyBindings(
        () => actionsOf(actions),
        () => shown,
    );
</script>

<DockedActionBar items={actions} states={shown.states} running={shown.running} {choice} onRun={shown.run} {controls} />
<ActionRunnerModal {runner} />
