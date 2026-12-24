<script lang="ts">
    import type { QueuedRun } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { announce } from '@ui-sdk/core';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { ProgressBar } from '@/components/patterns/progress-bar';
    import { useTranslator } from '@/lib/i18n';
    import { toastErrors } from '@/lib/writes';
    import { PROP } from './prop';

    let { run }: { run: QueuedRun } = $props();
    const t = useTranslator();
    const going = $derived(!run.isFinished && !run.isCancelled);
    const retryUrl = $derived(run.retryUrl);

    function stateOf() {
        // Only an import that failed can be tried again.
        if (run.isCancelled) return t(retryUrl ? 'imports.failed.state' : 'actions.queued.stopped');
        if (run.isFinished) return t('actions.queued.done');
        return t('actions.queued.progress', { progress: run.progress });
    }
    const said = $derived(stateOf());
    // An action on no record, such as a page's, runs on none.
    const title = $derived(
        run.records > 0 ? t('actions.queued.records', { label: run.label, count: run.records }) : run.label,
    );

    // A run that ends or stops while the page shows it says so; one that had ended before says nothing.
    let went = untrack(() => going);
    $effect(() => {
        const isGoing = going;
        if (went && !isGoing) {
            untrack(() => announce(`${title}: ${said}`));
            router.reload({ except: [PROP] });
        }
        went = isGoing;
    });
</script>

<li class="flex items-center gap-3 text-sm">
    <span class="min-w-0 flex-1 truncate font-medium">{title}</span>
    <ProgressBar value={run.progress} label={title} valueText={said} class="w-32 shrink-0" />
    <span aria-hidden="true" class="w-24 shrink-0 text-muted-foreground tabular-nums">{said}</span>
    {#if going}
        <Button
            variant="ghost"
            size="sm"
            aria-label={t('actions.queued.cancel', { label: run.label })}
            onclick={() => router.delete(run.cancelUrl, { preserveScroll: true, preserveState: true, only: [PROP] })}
        >
            {t('actions.cancel')}
        </Button>
    {/if}
    {#if retryUrl}
        <Button
            variant="ghost"
            size="sm"
            aria-label={t('actions.queued.retry', { label: run.label })}
            onclick={() => router.post(retryUrl, {}, { preserveScroll: true, onError: toastErrors })}
        >
            {t('imports.failed.retry')}
        </Button>
    {/if}
</li>
