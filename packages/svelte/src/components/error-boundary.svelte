<script lang="ts">
    import { reportFailure, resetFailedParts } from '@halogenhq/core';
    import { untrack, type Snippet } from 'svelte';

    // Keeps what a part throws as it draws in the part's place, where the user may try it again. What an event's
    // listener throws leaves the part drawn.
    let {
        children,
        fallback,
        resetKey,
        passes,
    }: {
        children: Snippet;
        fallback: Snippet<[retry: () => void, error: unknown]>;
        // The part draws again once it changes, as another page of the same component does.
        resetKey?: string;
        // The errors that go on to the boundary around this one.
        passes?: (error: unknown) => boolean;
    } = $props();

    let retry: (() => void) | undefined;

    function keep(error: unknown, reset: () => void) {
        if (passes?.(error)) throw error;
        reportFailure(error);
        retry = reset;
    }

    $effect(() => {
        void resetKey;
        untrack(() => retry?.());
        retry = undefined;
    });
</script>

<svelte:boundary onerror={keep}>
    {@render children()}
    {#snippet failed(error, reset)}
        {@render fallback(() => {
            resetFailedParts();
            reset();
        }, error)}
    {/snippet}
</svelte:boundary>
