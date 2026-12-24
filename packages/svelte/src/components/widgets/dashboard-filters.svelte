<script lang="ts">
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { applied } from '@/components/widgets/dashboard-filters-loading';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import DashboardFilterTrigger from './dashboard-filter-trigger.svelte';
    import FiltersForm from './dashboard-filters/filters-form.svelte';
    import { visit, type DashboardFiltersProps } from './dashboard-filters/props';

    // The row of filters under the page header's title, which the server validates from the query string before any widget
    // reads them. A phone shows the Filters button instead, so that the widgets start on the first screen.
    let props: DashboardFiltersProps = $props();

    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    let resetCount = $state(0);

    function reset() {
        visit(props.dashboard, {});
        resetCount += 1;
    }
</script>

{#if phone.current}
    <DashboardFilterTrigger {...props} />
{:else}
    {#key JSON.stringify([props.values, resetCount])}
        <FiltersForm {...props} inline>
            <SubmitButton variant="outline">{t('widgets.filters.apply')}</SubmitButton>
            {#if Object.keys(applied(props.values)).length > 0}
                <Button type="button" variant="ghost" onclick={reset}>{t('widgets.filters.reset')}</Button>
            {/if}
        </FiltersForm>
    {/key}
{/if}
