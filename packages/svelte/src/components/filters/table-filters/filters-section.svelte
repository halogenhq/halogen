<script lang="ts">
    import type { FiltersFormSection } from '@halogenhq/core';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';

    // The filters alone without a section, and under its heading otherwise.
    let { section, children: filters }: { section: FiltersFormSection | undefined; children: Snippet } = $props();

    const heading = $props.id();
</script>

{#if !section}
    <div>{@render filters()}</div>
{:else if !section.collapsible}
    <section class="flex flex-col gap-2" aria-labelledby={heading}>
        <span class="text-sm font-medium" id={heading}>{section.heading}</span>
        {#if section.description}
            <p class="text-sm text-muted-foreground">{section.description}</p>
        {/if}
        {@render filters()}
    </section>
{:else}
    <section aria-labelledby={heading}>
        <Collapsible class="flex flex-col gap-2" defaultOpen>
            <CollapsibleTrigger>
                {#snippet render({ props, state, children })}
                    <Button class="group -ms-2.75 self-start" type="button" variant="ghost" size="sm" {...props}>
                        {@render children?.(state)}
                    </Button>
                {/snippet}
                <span class="text-sm font-medium" id={heading}>{section.heading}</span>
                <ChevronDownIcon class="transition-transform group-data-closed:-rotate-90" />
            </CollapsibleTrigger>
            <CollapsibleContent class="flex flex-col gap-2" keepMounted>
                {#if section.description}
                    <p class="text-sm text-muted-foreground">{section.description}</p>
                {/if}
                {@render filters()}
            </CollapsibleContent>
        </Collapsible>
    </section>
{/if}
