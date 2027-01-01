<script lang="ts">
    import type { Action, ActionItem, RecordActionState, Resource } from '@halogenhq/core';
    import { linkedOnNone, type PrimaryChoice } from '@halogenhq/core/action-items';
    import { actionsOf } from '@halogenhq/core/action-run';
    import type { Snippet } from 'svelte';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { toast } from '@/lib/toast';
    import { useHeaderKeyBindings } from '@/lib/use-action-key-bindings.svelte';
    import { useActionLink } from '@/lib/use-action-link.svelte';
    import HeaderActionBar from './header-action-bar.svelte';
    import ResourceDialogs from './resource-dialogs.svelte';
    import { useResourceActions } from './use-resource-actions.svelte';

    // An action that the policy denies with `authorizationNotification` shows the denial as a toast, and doesn't run.
    let {
        resource,
        actions,
        states,
        choice = 'auto',
        deepLinks = false,
        primary,
        class: className,
    }: {
        resource: Resource;
        // They run on no record.
        actions: ActionItem[];
        // The page doesn't show an action without a state.
        states: Record<string, RecordActionState>;
        // Without `primary`.
        choice?: PrimaryChoice;
        // Whether the page's address may name one of the actions.
        deepLinks?: boolean;
        // Such as the list's New button.
        primary?: Snippet;
        class?: string;
    } = $props();
    const panel = usePanel();
    const runner = useActionRunner(() => ({
        slug: resource.slug,
        resourceUrl: `${panel.current.path}/${resource.slug}`,
        uploads: { resource: resource.slug },
    }));
    const resourceActions = useResourceActions(() => ({ resource, runner }));
    const flat = $derived(actionsOf(actions));
    const running = $derived(flat.find(resourceActions.isRunning)?.name);

    function run(action: Action, trigger: HTMLElement | null) {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        resourceActions.run(action, trigger);
    }
    // An empty list offers some of its header's again, which stay out.
    useHeaderKeyBindings(
        () => (deepLinks ? flat : []),
        () => ({ states, run, running }),
    );
    useActionLink((link) => {
        const action = deepLinks && linkedOnNone(link, flat, states);
        if (action) run(action, null);
        return Boolean(action);
    });
</script>

<HeaderActionBar
    items={actions}
    {states}
    {running}
    choice={primary ? 'none' : choice}
    {primary}
    onRun={run}
    class={className}
/>
<ActionRunnerModal {runner} />
<ResourceDialogs actions={resourceActions} />
