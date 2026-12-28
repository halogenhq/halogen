<script lang="ts">
    import { Button } from '@/components/patterns/button';
    import { FilterButton } from '@/components/patterns/filter-button';
    import { useIsPageHeader } from '@/components/patterns/page-header';
    import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
    import { applied } from './dashboard-filters/filters-row';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import FiltersForm from './dashboard-filters/filters-form.svelte';
    import { visit, type DashboardFiltersProps } from './dashboard-filters/props';

    // The filters behind a button, in a popover or a phone's sheet, which closes once they apply.
    let props: DashboardFiltersProps = $props();

    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    const size = useIsPageHeader() ? 'lg' : 'default';
    let open = $state(false);
    const active = $derived(Object.keys(applied(props.values)).length);

    function reset() {
        visit(props.dashboard, {});
        open = false;
    }
</script>

<!-- The tools that arrange the dashboard take its place on a phone. -->
<div class="flex min-w-0 flex-col gap-2 max-sm:has-[~[data-customizing]]:hidden">
    <Popover bind:open presentation={phone.current ? 'sheet' : 'popover'}>
        <PopoverTrigger>
            {#snippet render({ props: trigger })}
                <FilterButton class="self-start" {...trigger} count={active} {size} />
            {/snippet}
        </PopoverTrigger>
        <PopoverContent class="responsive-dialog w-80 max-w-(--available-width) p-4" align="start">
            <div class="flex items-center justify-between gap-2">
                <PopoverTitle>{t('table.filters.label')}</PopoverTitle>
                {#if active > 0}
                    <Button variant="ghost" size="sm" onclick={reset}>{t('table.filters.reset')}</Button>
                {/if}
            </div>
            <FiltersForm {...props} onApplied={() => (open = false)}>
                <Button class="self-end" type="submit">{t('widgets.filters.apply')}</Button>
            </FiltersForm>
        </PopoverContent>
    </Popover>
</div>
