<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const AddFilterMenu = lazyPart(() => import('@/components/filters/add-filter-menu.svelte'), 'AddFilterMenu');
</script>

<script lang="ts">
    import { sameJson, type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
    import { changedFilters, filtersFormParts, shownFilters, type FilterLabels } from '@halogenhq/core/filters';
    import { gridColumns } from '@halogenhq/core/grid';
    import { onDestroy, untrack } from 'svelte';
    import { GridLayout } from '@/components/fields/grid';
    import { Button } from '@/components/patterns/button';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import FilterControl from './filter-control.svelte';
    import FiltersSection from './filters-section.svelte';
    import { isWritten, type FiltersTable } from './props';

    // How long, in milliseconds, a live list waits for the user to stop writing a rule or a form's field.
    const WRITING_DELAY = 500;

    let {
        table,
        values,
        labels,
        forms,
        optionsUrl,
        deferred,
        body,
        onApply,
        onApplied,
    }: {
        table: FiltersTable;
        values: Record<string, FilterValue>;
        labels: FilterLabels;
        forms?: Record<string, FilterForm>;
        optionsUrl: string;
        // A change waits for Apply, which then runs one list query for every change.
        deferred: boolean;
        // The class of the filters' box in a dialog, where it alone scrolls and Apply stays in reach.
        body?: string;
        onApply: (values: Record<string, FilterValue>) => void;
        onApplied?: () => void;
    } = $props();

    const t = useTranslator();
    let form: HTMLFormElement;
    export function submit() {
        form.requestSubmit();
    }

    let draft = $state.raw(untrack(() => values));
    let added = $state<string[]>([]);
    // What the list filters by, or is about to.
    let applied = untrack(() => values);
    let seen = applied;
    $effect.pre(() => {
        applied = values;
        if (!sameJson(values, seen)) draft = values;
        seen = values;
    });

    let timer: ReturnType<typeof setTimeout> | undefined;
    onDestroy(() => clearTimeout(timer));

    function apply(next: Record<string, FilterValue>) {
        clearTimeout(timer);
        if (changedFilters(applied, next) === 0) return;
        applied = next;
        onApply(next);
    }

    function change(filter: Filter, value: FilterValue | undefined) {
        const next = { ...draft };
        if (value === undefined) delete next[filter.name];
        else next[filter.name] = value;
        draft = next;
        if (deferred) return;
        clearTimeout(timer);
        if (isWritten(filter)) timer = setTimeout(() => apply(next), WRITING_DELAY);
        else apply(next);
    }

    function finish(event: SubmitEvent) {
        event.preventDefault();
        apply(draft);
        onApplied?.();
    }

    const shown = $derived(shownFilters(table.filters, draft, added));
    const addable = $derived(table.filters.filter((filter) => !shown.includes(filter)));
    const changes = $derived(changedFilters(values, draft));
    const maxHeight = $derived(table.filtersFormMaxHeight ?? undefined);
    const parts = $derived(
        filtersFormParts(shown, table.filtersFormSchema).map(({ part, filters }) => ({
            section: part?.kind === 'section' ? part : undefined,
            columns: gridColumns(part?.columns ?? table.filtersFormColumns),
            filters,
        })),
    );
</script>

<form class={body ? 'contents' : 'flex flex-col gap-3'} bind:this={form} novalidate onsubmit={finish}>
    <div
        class={cn('flex flex-col gap-4', body ?? (maxHeight && '-m-1 overflow-y-auto p-1'))}
        style:max-height={maxHeight}
    >
        {#each parts as part, index (index)}
            <FiltersSection section={part.section}>
                <GridLayout class="gap-x-4 gap-y-3" columns={part.columns}>
                    {#each part.filters as filter (filter.name)}
                        <FilterControl
                            {filter}
                            value={draft[filter.name]}
                            applied={values[filter.name]}
                            form={forms?.[filter.name]}
                            labels={labels[filter.name] ?? {}}
                            {optionsUrl}
                            onChange={(value) => change(filter, value)}
                        />
                    {/each}
                </GridLayout>
            </FiltersSection>
        {/each}
    </div>
    <!-- A sidebar scrolls on its own, with Apply always in reach. -->
    {#if addable.length > 0 || deferred}
        <div
            class={cn(
                'flex flex-wrap items-center gap-2',
                deferred && 'in-[aside]:sticky in-[aside]:bottom-0 in-[aside]:bg-card in-[aside]:py-2',
            )}
        >
            {#if addable.length > 0}
                <Suspense>
                    <AddFilterMenu filters={addable} onAdd={(name: string) => (added = [...added, name])}>
                        {#snippet trigger({ props, children })}
                            <Button type="button" variant="outline" {...props}>{@render children()}</Button>
                        {/snippet}
                    </AddFilterMenu>
                    {#snippet fallback()}
                        <Skeleton class="h-8 w-28" aria-hidden="true" />
                    {/snippet}
                </Suspense>
            {/if}
            {#if deferred}
                <Button class="ms-auto" type="submit">
                    {t('table.filters.apply')}
                    {#if changes > 0}
                        <StatusBadge>
                            <span aria-hidden="true">{changes}</span>
                            <span class="sr-only">{t('table.filters.changes', { count: changes })}</span>
                        </StatusBadge>
                    {/if}
                </Button>
            {/if}
        </div>
    {/if}
</form>
