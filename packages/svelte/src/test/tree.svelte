<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { Node } from './nodes.svelte';
    import Tree from './tree.svelte';

    // What a test describes with `node`, drawn. A part keeps its state while its place holds the same component.
    let { of }: { of: Node } = $props();

    const parts = $derived(
        of && typeof of === 'object' && !Array.isArray(of) && typeof of.of !== 'string' ? Object.keys(of.parts) : [],
    );
    // A snippet for each part, which keeps its identity as the test draws again.
    const made = new Map<string, Snippet>();
    const snippetOf = (name: string) => {
        const call = part as unknown as (anchor: unknown, name: () => string, given: unknown) => void;
        const made1 = made.get(name) ?? ((anchor: unknown, given: unknown) => call(anchor, () => name, given));
        made.set(name, made1 as unknown as Snippet);
        return made1;
    };
    const snippets = $derived(Object.fromEntries(parts.map((name) => [name, snippetOf(name)])));
</script>

{#snippet part(name: string, given: unknown)}
    {#if of && typeof of === 'object' && !Array.isArray(of)}<Tree of={of.parts[name]?.(given)} />{/if}
{/snippet}

{#if Array.isArray(of)}
    {#each of as each, index (index)}<Tree of={each} />{/each}
{:else if of && typeof of === 'object'}
    {#if typeof of.of === 'string'}
        <svelte:element this={of.of} {...of.props}><Tree of={of.parts.children?.()} /></svelte:element>
    {:else}
        {@const Part = of.of}
        <Part {...of.props} {...snippets} />
    {/if}
{:else if of}{of}{/if}
