<script lang="ts">
    import { defersFilters, isCollapsible } from '@halogenhq/core/filters';
    import FilterIcon from '@lucide/svelte/icons/filter';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { useTranslator } from '@/lib/i18n';
    import FiltersForm from './filters-form.svelte';
    import type { FiltersProps } from './props';

    let { table, layout, values, labels, forms, optionsUrl, onApply }: FiltersProps = $props();

    const t = useTranslator();
    let open = $state(true);
    const form = $derived({
        table,
        values,
        labels,
        forms,
        optionsUrl,
        deferred: defersFilters(table, layout),
    });
</script>

{#if !isCollapsible(layout)}
    <div role="group" aria-label={t('table.filters.label')}><FiltersForm {...form} {onApply} /></div>
{:else}
    <Collapsible class="flex flex-col gap-3" bind:open>
        <CollapsibleTrigger>
            {#snippet render({ props, state, children })}
                <Button class="self-start" variant="outline" {...props}>{@render children?.(state)}</Button>
            {/snippet}
            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
            {open ? t('table.filters.hide') : t('table.filters.show')}
        </CollapsibleTrigger>
        <CollapsibleContent keepMounted>
            <div role="group" aria-label={t('table.filters.label')}><FiltersForm {...form} {onApply} /></div>
        </CollapsibleContent>
    </Collapsible>
{/if}
