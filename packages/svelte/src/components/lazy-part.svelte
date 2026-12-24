<script lang="ts">
    import { getContext, untrack } from 'svelte';
    import { PARTS_LOADING, type Part } from '@/lib/lazy';

    // Draws a part (`lazyPart`), at once when its code has loaded.
    let { part, props }: { part: Part; props: Record<string, unknown> } = $props();
    const wait = getContext<(() => () => void) | undefined>(PARTS_LOADING);

    let Loaded = $state.raw(untrack(() => part.loaded));
    let failure = $state.raw<{ error: unknown }>();

    $effect(() => {
        if (Loaded || failure) return;
        let isWaiting = true;
        const stopWaiting = untrack(() => wait?.());
        // With the part, so that the fallback goes before what the part draws in its place comes, such as a dialog's
        // title.
        const settle = () => {
            if (isWaiting) stopWaiting?.();
            isWaiting = false;
        };
        void part.start().then(
            (component) => {
                if (isWaiting) Loaded = component;
                settle();
            },
            (error: unknown) => {
                if (isWaiting) failure = { error };
                settle();
            },
        );
        return () => untrack(settle);
    });

    // The boundary around the part takes what it throws as it draws.
    function fail(error: unknown): string {
        throw error;
    }
</script>

{#if Loaded}<Loaded {...props} />{:else if failure}{fail(failure.error)}{/if}
