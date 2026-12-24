<script lang="ts">
    import { WhenVisible } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import FileProps from '@/components/files/file-props.svelte';
    import { useFileProps } from '@/components/files/file-refresh';
    import { useIsWriting } from '@/lib/writes';
    import type { InfolistContext } from './context';
    import EntriesSkeleton from './entries-skeleton.svelte';

    // The page that a write in flight lands on would replace the entries' states that load before it, so they load
    // after.
    let {
        section,
        heading,
        context,
        children,
    }: { section: string; heading: string; context: InfolistContext; children: Snippet<[InfolistContext]> } = $props();
    const writing = useIsWriting();
    const states = $derived(context.lazyEntries[section]);
    const prop = $derived(`lazyEntries.${section}`);
    // The section's own prop holds its files.
    const around = useFileProps();
</script>

{#snippet fallback()}<EntriesSkeleton label={heading} />{/snippet}

{#if states}
    <FileProps value={around.current ? [prop] : null}>
        {@render children({
            ...context,
            values: { ...context.values, ...states.values },
            urls: { ...context.urls, ...states.urls },
        })}
    </FileProps>
{:else if writing.current}
    {@render fallback()}
{:else}
    <WhenVisible data={prop} {fallback}>{@render fallback()}</WhenVisible>
{/if}
