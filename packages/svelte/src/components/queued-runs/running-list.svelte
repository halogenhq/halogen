<script lang="ts">
    import { cancelRun, isGoing, queuedRuns, runTitle } from '@halogenhq/core';
    import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';
    import RunProgress from './run-progress.svelte';

    // Those that go on, above the notifications that those that ended left.
    const t = useTranslator();
    const going = useSnapshot(queuedRuns, (runs) => runs.filter(isGoing));
</script>

{#if going.current.length}
    <ul aria-label={t('actions.queued.running')}>
        {#each going.current as run (run.id)}
            <li class="flex gap-3 border-b px-4 py-3">
                <LoaderCircleIcon
                    aria-hidden="true"
                    class="mt-0.5 size-5 shrink-0 animate-spin text-muted-foreground"
                />
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <p class="text-sm font-medium wrap-anywhere">{runTitle(run, t)}</p>
                    <RunProgress {run} {t} />
                </div>
                {#if run.cancelUrl}
                    <Button
                        variant="outline"
                        size="sm"
                        class="self-center"
                        aria-label={t('actions.queued.cancel', { label: run.label })}
                        onclick={() => cancelRun(run)}
                    >
                        {t('actions.cancel')}
                    </Button>
                {/if}
            </li>
        {/each}
    </ul>
{/if}
