<script lang="ts">
    import { resolveUrl, type Action, type ActionItem, type RecordActionState } from '@halogenhq/core';
    import { linkedOnNone } from '@halogenhq/core/action-items';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { DockedActionBar } from '@/components/actions/header-actions';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { toast } from '@/lib/toast';
    import { useActionKeyBindings } from '@/lib/use-action-key-bindings.svelte';
    import { useActionLink } from '@/lib/use-action-link.svelte';

    // A page's actions run on no record, at the page's own URL, whatever draws its content. On a phone they dock as a
    // record's do.
    let {
        actions: items,
        states,
        controls,
    }: { actions: ActionItem[]; states: Record<string, RecordActionState>; controls?: Snippet } = $props();
    const page = usePage();
    const panel = usePanel();
    const url = $derived(resolveUrl(page.url).pathname);
    const slug = $derived(url.slice(panel.current.path.length + 1));
    const runner = useActionRunner(() => ({ slug, resourceUrl: url, uploads: { page: slug } }));
    const actions = $derived(actionsOf(items));
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
    const running = $derived(actions.find((action) => runner.running === endpoint(action))?.name);

    function run(action: Action, trigger: HTMLElement | null) {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        runner.run(action, endpoint(action), trigger);
    }
    useActionKeyBindings(
        () => actions,
        () => ({ states, run, running }),
    );
    useActionLink((link) => {
        const action = linkedOnNone(link, actions, states);
        if (action) run(action, null);
        return action !== undefined;
    });
</script>

<DockedActionBar {items} {states} {running} choice="auto" onRun={run} {controls} />
<ActionRunnerModal {runner} />
