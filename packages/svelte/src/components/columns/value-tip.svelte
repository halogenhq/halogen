<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Tip } from '@/components/patterns/tip';

    // The value alone without a text. Inside a link (`inLink`), the value itself shows the tooltip, since a link holds
    // no button.
    let {
        text,
        type,
        inLink = false,
        class: className,
        children: content,
    }: {
        text: string | null | undefined;
        type?: 'label' | 'description';
        inLink?: boolean;
        class?: string;
        children: Snippet;
    } = $props();
</script>

{#snippet inline({ props }: { props: object })}<span {...props}>{@render content()}</span>{/snippet}

{#if text}
    <Tip {text} {type} class={className} render={inLink ? inline : undefined}>
        {#snippet children()}{@render content()}{/snippet}
    </Tip>
{:else}
    {@render content()}
{/if}
