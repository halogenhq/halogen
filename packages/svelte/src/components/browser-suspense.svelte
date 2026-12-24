<script lang="ts">
    import type { Snippet } from 'svelte';
    import Loading from '@/components/loading.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';

    // For what only a browser draws, such as an editor: the server's page holds `fallback` in its place, and loads none
    // of its code.
    let { children, fallback, failed }: { children: Snippet; fallback?: Snippet; failed?: Snippet } = $props();
    const hydrated = useIsHydrated();
</script>

{#if hydrated.current}
    <Suspense {children} {fallback} {failed} />
{:else}
    <Loading children={fallback} />
{/if}
