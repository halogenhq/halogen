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
        let isShown = true;
        void part.start().then(
            (component) => {
                if (isShown) Loaded = component;
            },
            (error: unknown) => {
                if (isShown) failure = { error };
            },
        );
        const done = untrack(() => wait?.());
        return () => {
            isShown = false;
            untrack(() => done?.());
        };
    });

    // The boundary around the part takes what it throws as it draws.
    function fail(error: unknown): string {
        throw error;
    }
</script>

{#if Loaded}<Loaded {...props} />{:else if failure}{fail(failure.error)}{/if}
