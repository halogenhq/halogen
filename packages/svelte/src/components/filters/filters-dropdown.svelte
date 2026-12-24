<script module lang="ts">
    import type { Width } from '@halogenhq/core';

    const DROPDOWN_WIDTHS: Record<Width, string> = {
        sm: 'w-sm',
        md: 'w-md',
        lg: 'w-lg',
        xl: 'w-xl',
        '2xl': 'w-2xl',
        '3xl': 'w-3xl',
        '4xl': 'w-4xl',
        '5xl': 'w-5xl',
        '6xl': 'w-6xl',
        '7xl': 'w-7xl',
        full: 'w-(--available-width)',
    };
</script>

<script lang="ts">
    import { defersFilters } from '@halogenhq/core/filters';
    import FiltersHeading from '@/components/filters/filters-heading.svelte';
    import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
    import { FilterButton } from '@/components/patterns/filter-button';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { table, layout, values, labels, forms, optionsUrl, onApply, onReset }: FiltersProps = $props();

    const t = useTranslator();
    const heading = $props.id();
    let open = $state(false);
</script>

<Popover bind:open>
    <PopoverTrigger>
        {#snippet render({ props })}
            <FilterButton {...props} count={Object.keys(values).length} />
        {/snippet}
    </PopoverTrigger>
    <PopoverContent
        class={cn(
            'responsive-dialog @container max-w-(--available-width) gap-3 p-4',
            table.filtersFormWidth && DROPDOWN_WIDTHS[table.filtersFormWidth],
        )}
        align="end"
        aria-labelledby={heading}
    >
        <FiltersHeading {values} {onReset}>
            <h2 class="text-base font-medium" id={heading}>{t('table.filters.label')}</h2>
        </FiltersHeading>
        <FiltersForm
            {table}
            {values}
            {labels}
            {forms}
            {optionsUrl}
            deferred={defersFilters(table, layout)}
            {onApply}
            onApplied={() => (open = false)}
        />
    </PopoverContent>
</Popover>
