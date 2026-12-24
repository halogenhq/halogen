<script lang="ts">
    import { isWriting, yieldToWrites } from '@halogenhq/core';
    import { router, usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { useIsWriting } from '@/lib/writes';

    // Shows `children` once the page has `prop`, or once its load failed and the page rescued it. Inertia's
    // `<WhenVisible>` asks even during a write, whose page replaces what it loads, and asks again for a prop that the
    // page rescued for as long as it shows; this asks once, after the write.
    let {
        prop,
        eager = false,
        wait = false,
        fallback,
        children,
    }: { prop: string; eager?: boolean; wait?: boolean; fallback?: Snippet; children: Snippet } = $props();

    const page = usePage();
    // The server leaves `rescuedProps` out when it rescued none.
    const loaded = $derived(page.props[prop] !== undefined || !!page.rescuedProps?.includes(prop));
    const writing = useIsWriting();
    let shown = $state(false);
    let fetching = false;

    function watchShown(node: HTMLElement) {
        // A busy page can report several changes at once, oldest first, as its layout moves before the observer runs.
        const observer = new IntersectionObserver((entries) => (shown = entries.at(-1)!.isIntersecting));
        observer.observe(node);
        return () => observer.disconnect();
    }

    $effect(() => {
        if (loaded || wait || !(shown || eager) || writing.current || isWriting() || fetching) return;
        fetching = true;
        router.reload(yieldToWrites({ only: [prop], preserveErrors: true, onFinish: () => (fetching = false) }));
    });
</script>

{#if loaded}{@render children()}{:else}<div {@attach !eager && watchShown}>{@render fallback?.()}</div>{/if}
