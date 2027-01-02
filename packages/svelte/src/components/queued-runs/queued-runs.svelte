<script lang="ts">
    import { isGoing, QUEUED_RUNS, queuedRuns, RUNS_INTERVAL } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { dismissToast, toast } from '@/lib/toast';
    import { useIsLive, usePolling } from '@/lib/use-polling.svelte';

    // The layout's follower of the user's background runs, each of which has a toast. In a panel that broadcasts,
    // each job refreshes the prop over the socket. Without one, the runs reload alone while one of them goes on.
    const t = useTranslator();
    const panel = usePanel();
    const page = usePage();
    const runs = $derived(page.props.queuedRuns);
    const live = useIsLive(() => [QUEUED_RUNS]);
    usePolling(
        RUNS_INTERVAL,
        () => ({ only: [QUEUED_RUNS] }),
        () => runs?.some(isGoing) === true && !live.current,
    );
    $effect(() => {
        const next = runs;
        untrack(() => queuedRuns.follow(next, { t, panel: panel.current, toast, dismissToast }));
    });
</script>
