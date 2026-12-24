<script lang="ts">
    import { untrack } from 'svelte';
    import { usePolling } from '@/lib/use-polling.svelte';

    let { prop, interval }: { prop: string; interval: number } = $props();
    usePolling(
        untrack(() => interval),
        () => ({ only: [prop] }),
        () => true,
    );
</script>
