<script lang="ts">
    import { untrack } from 'svelte';
    import { useIsLive, usePolling } from '@/lib/use-polling.svelte';

    let { prop, interval }: { prop: string; interval: number } = $props();
    const live = useIsLive(() => [prop]);
    usePolling(
        untrack(() => interval),
        () => ({ only: [prop] }),
        () => !live.current,
    );
</script>
