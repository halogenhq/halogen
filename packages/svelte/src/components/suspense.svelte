<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import Loading from '@/components/loading.svelte';
    import PartBoundary from '@/components/part-boundary.svelte';
    import { PARTS_LOADING } from '@/lib/lazy';

    // Every boundary of the renderer is this one, whose fallback counts as loading (`whenLoaded`). It follows the content
    // while a part inside is on its way. `failed` shows in place of the notice of a part whose code didn't load, where a
    // notice has no room. `children` takes whether a part inside is on its way, for what shows with it.
    let {
        children,
        fallback,
        failed,
    }: { children: Snippet<[isWaiting: boolean]>; fallback?: Snippet; failed?: Snippet } = $props();

    let waiting = $state(0);
    setContext(PARTS_LOADING, () => {
        waiting += 1;
        return () => (waiting -= 1);
    });
</script>

<PartBoundary {failed}>
    {@render children(waiting > 0)}{#if waiting > 0}<Loading children={fallback} />{/if}
</PartBoundary>
