<script lang="ts">
    import { limitWords, trimEnd } from '@halogenhq/core';
    import { Tip } from '@/components/patterns/tip';

    // The text cut after its words or characters, with the whole of it in a tooltip.
    let { text, words, limit }: { text: string; words?: number | null; limit?: number | null } = $props();

    const cut = $derived.by(() => {
        const kept = words ? limitWords(text, words).text : text;
        const characters = Array.from(kept);
        return limit && characters.length > limit ? `${trimEnd(characters.slice(0, limit).join(''))}…` : kept;
    });
</script>

{#if cut === text}
    {text}
{:else}
    <Tip type="label" {text}>
        {#snippet render({ props })}<span {...props}>{cut}</span>{/snippet}
    </Tip>
{/if}
