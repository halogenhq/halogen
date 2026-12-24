<script module lang="ts">
    // How often the runs reload in a panel that doesn't broadcast, in milliseconds.
    const POLLING_INTERVAL = 3000;
</script>

<script lang="ts">
    import { usePage } from '@inertiajs/svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { usePolling } from '@/lib/use-polling.svelte';
    import { PROP } from './prop';
    import Run from './run.svelte';

    // The runs stay until a run's notification sums them up. In a panel that broadcasts, the prop is live and each
    // chunk's job refreshes it; otherwise the runs reload alone while one of them goes on. The page reloads what it
    // shows once a run ends, all but the runs, which keep the one that ended until the next visit.
    const t = useTranslator();
    const panel = usePanel();
    const page = usePage();
    const runs = $derived(page.props.queuedRuns ?? []);
    const going = $derived(runs.some((run) => !run.isFinished && !run.isCancelled));
    usePolling(
        POLLING_INTERVAL,
        () => ({ only: [PROP] }),
        () => going && !panel.current.broadcasting,
    );
</script>

{#if runs.length}
    <ul
        data-action-progress=""
        aria-label={t('actions.queued.running')}
        class="flex flex-col gap-2 border-b bg-muted/40 px-4 sm:px-6 xl:px-8 py-2"
    >
        {#each runs as run (run.id)}<Run {run} />{/each}
    </ul>
{/if}
