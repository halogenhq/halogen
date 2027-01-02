<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { Drawn, Part } from '.';
    import Nodes from './nodes.svelte';

    let { of }: { of: Drawn } = $props();

    const node = $derived(of && typeof of === 'object' && !Array.isArray(of) ? of : undefined);
    // Each snippet keeps its identity as the test draws again.
    const kept = new Map<string, Snippet>();
    function snippetOf(name: string): Snippet {
        const call = inside as unknown as (anchor: unknown, name: () => string, given: () => unknown) => void;
        const snippet =
            kept.get(name) ??
            (((anchor: unknown, given?: () => unknown) =>
                call(anchor, () => name, given ?? (() => undefined))) as Snippet);
        kept.set(name, snippet);
        return snippet;
    }
    const names = $derived(node ? Object.keys(node.snippets) : []);
    const snippets = $derived(Object.fromEntries(names.map((name) => [name, snippetOf(name)])));
</script>

{#snippet inside(name: string, given: unknown)}<Nodes of={node?.snippets[name]?.(given)} />{/snippet}

{#if Array.isArray(of)}
    {#each of as each, index (index)}<Nodes of={each} />{/each}
{:else if typeof of === 'string'}
    {of}
{:else if typeof of === 'function'}
    {@render of()}
{:else if node}
    {const { is: Is, given }: Part = $derived(node)}
    {#if typeof Is === 'string'}
        <svelte:element this={Is} {...given}><Nodes of={node.snippets.children?.()} /></svelte:element>
    {:else}
        <Is {...given} {...snippets} />
    {/if}
{/if}
