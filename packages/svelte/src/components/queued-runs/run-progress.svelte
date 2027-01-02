<script lang="ts">
    import { runState, runTitle, type QueuedRun, type Translator } from '@halogenhq/core';
    import { ProgressBar } from '@/components/patterns/progress-bar';

    let { run, t }: { run: QueuedRun; t: Translator } = $props();
</script>

{#if run.progress === undefined || run.isCancelled}
    <p class="text-sm text-muted-foreground">{runState(run, t)}</p>
{:else}
    {const progress = $derived(t('actions.queued.progress', { progress: run.progress }))}
    <div class="flex h-5 items-center gap-3">
        <ProgressBar value={run.progress} label={runTitle(run, t)} valueText={progress} class="min-w-0 flex-1" />
        <span aria-hidden="true" class="text-sm text-muted-foreground tabular-nums">{progress}</span>
    </div>
{/if}
