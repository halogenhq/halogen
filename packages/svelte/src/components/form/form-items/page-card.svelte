<script lang="ts">
    import { CARD_WIDTH, type PageCard } from '@halogenhq/core/page-cards';
    import { GridLayout } from '@/components/fields/grid';
    import type { FormContext } from '@/components/form/form-field';
    import { SectionBody, SectionCard } from '@/components/patterns/section';
    import { cn } from '@/lib/cn';
    import FormItems from './items.svelte';

    let { card, hidden, context }: { card: PageCard; hidden: boolean; context: FormContext } = $props();
</script>

<div {hidden} class={cn('col-span-full min-w-0', !card.fills && CARD_WIDTH)}>
    <SectionCard>
        <SectionBody>
            <GridLayout columns={context.columns}>
                <FormItems components={card.components} columns={context.columns} fallback="full" {context} />
            </GridLayout>
        </SectionBody>
    </SectionCard>
</div>
