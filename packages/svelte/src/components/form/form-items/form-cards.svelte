<script lang="ts">
    import type { Component } from '@halogenhq/core';
    import { isCardHidden } from '@halogenhq/core/form-layout';
    import { CARD_WIDTH, pageCards } from '@halogenhq/core/page-cards';
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import { useInCard } from '@/components/patterns/section';
    import { Separator } from '@/components/ui/separator';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import FormItems from './items.svelte';
    import PageCard from './page-card.svelte';

    // Core's `pageCards`: a component that draws its own card shows as it is, and each run of the others sits in a card
    // of its own, where a section is drawn flat. In a card that holds the whole form, a line parts them.
    let { components, context }: { components: Component[]; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const cards = $derived(pageCards(components, context.operation));
    const nested = $derived({ ...context, nested: true });
    const inCard = useInCard();
    const empty = useFormSelector(store, () => cards.map((card) => isCardHidden(card, store, context.operation)));
    const first = $derived(empty.current.indexOf(false));
</script>

{#each cards as card, index (index)}
    {#if inCard && index > first && !empty.current[index]}<Separator class="col-span-full" />{/if}
    {#if card.framed}
        <FormItems
            components={card.components}
            columns={context.columns}
            fallback="full"
            {context}
            itemClass={card.fills ? undefined : CARD_WIDTH}
        />
    {:else}
        <PageCard {card} hidden={empty.current[index]} context={nested} />
    {/if}
{/each}
