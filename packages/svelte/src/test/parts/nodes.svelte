<script lang="ts">
    import type { Drawn } from '.';
    import Nodes from './nodes.svelte';

    let { of }: { of: Drawn } = $props();
</script>

{#if Array.isArray(of)}
    {#each of as node, index (index)}<Nodes of={node} />{/each}
{:else if typeof of === 'string'}
    {of}
{:else if typeof of === 'function'}
    {@render of()}
{:else if of}
    {@const { is: Is, given, children } = of}
    {#if typeof Is === 'string'}
        <svelte:element this={Is} {...given}>
            {#if children}<Nodes of={children()} />{/if}
        </svelte:element>
    {:else if children}
        <Is {...given}><Nodes of={children()} /></Is>
    {:else}
        <Is {...given} />
    {/if}
{/if}
