<script module lang="ts">
    import * as icons from '@lucide/svelte';
    import type { Component, Snippet } from 'svelte';

    const files = import.meta.glob<Record<string, Component>>('../src/components/ui/*/index.ts', { eager: true });
    const parts = { ...icons, ...Object.assign({}, ...Object.values(files)) } as Record<string, Component<any>>;
</script>

<script lang="ts">
    import type { Drawn } from './draw';
    import type { Props } from './scenes';
    import Self from './node.svelte';

    let { node }: { node: Drawn | string } = $props();
</script>

{#if typeof node === 'string'}
    {node}
{:else}
    {@const Part = parts[node.type]}
    {#snippet children()}{#each node.children as child, index (index)}<Self node={child} />{/each}{/snippet}
    <!-- A part takes what it draws itself as in its `render` snippet. -->
    {#snippet render({ props, state, children }: { props: Props; state?: unknown; children?: Snippet<[unknown]> })}
        {@const [name, own] = node.as!}
        {@const As = parts[name]}
        {#if As}
            <As {...props} {...own}>{@render children?.(state)}</As>
        {:else}
            <svelte:element this={name} {...props} {...own}>{@render children?.(state)}</svelte:element>
        {/if}
    {/snippet}
    {#if !Part}
        <svelte:element this={node.type} {...node.props}>{@render children()}</svelte:element>
    {:else}
        <Part {...node.props} {...node.as ? { render } : {}} {...node.children.length > 0 ? { children } : {}} />
    {/if}
{/if}
