<script lang="ts">
    import { queuedRuns, type Translator } from '@halogenhq/core';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';
    import RunProgress from './run-progress.svelte';

    // It reads the run by itself, as a toast that changes is announced again.
    let { id, t }: { id: string; t: Translator } = $props();
    const run = useSnapshot(queuedRuns, (runs) => runs.find((run) => run.id === id));
</script>

{#if run.current}<RunProgress run={run.current} {t} />{/if}
