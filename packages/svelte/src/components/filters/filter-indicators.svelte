<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The filter behind a chip, which shows only on some visits.
    const QuickFilter = lazyPart(() => import('@/components/filters/quick-filter.svelte'), 'QuickFilter');
</script>

<script lang="ts">
    import type { Filter, FilterForm, FilterIndicator, FilterValue } from '@halogenhq/core';
    import {
        formFilterRecord,
        indicatorOf,
        isBuiltinFilter,
        isCustomFilter,
        isOnOff,
        type FilterLabels,
    } from '@halogenhq/core/filters';
    import { focusList } from '@halogenhq/core/table';
    import { tick } from 'svelte';
    import AddFilterMenu from '@/components/filters/add-filter-menu.svelte';
    import { Button } from '@/components/patterns/button';
    import { FilterChips, type FilterChip } from '@/components/patterns/filter-button';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';

    // A chip opens its filter, which applies as it changes, and its button removes it. A custom filter's indicator that
    // names a field of its form clears that field alone, and one that isn't removable has no button.
    let {
        filters,
        values,
        labels,
        forms,
        indicators = {},
        promoted = [],
        optionsUrl,
        onChange,
        onReset,
    }: {
        filters: Filter[];
        values: Record<string, FilterValue>;
        labels: FilterLabels;
        // What the filters' forms hold, by filter name.
        forms?: Record<string, FilterForm>;
        // The chips that the server gives a custom filter's input, by filter name.
        indicators?: Record<string, FilterIndicator[]>;
        // The filters that say so beside the search already, where the list has room for them.
        promoted?: Filter[];
        optionsUrl: string;
        onChange: (name: string, value: FilterValue | undefined) => void;
        onReset: () => void;
    } = $props();

    type Said = Pick<FilterChip, 'label' | 'onRemove'>;
    type Chip = FilterChip & { filter: Filter; place: number; isAdded: boolean };

    const t = useTranslator();
    // The chip whose filter is open, which stays while it is, though the filter keeps nothing yet, or no longer.
    let open = $state.raw<{ filter: string; chip: number; added: boolean } | null>(null);
    // The filter whose first value is on its way to the list, whose chip waits for it.
    let sent = $state<string | null>(null);
    $effect.pre(() => {
        if (sent !== null && values[sent] !== undefined) sent = null;
    });

    let addMenu = $state<ReturnType<typeof AddFilterMenu> | null>(null);
    // A chip that leaves as its filter closes gives the focus to the button that added it.
    async function close(filter: string) {
        open = null;
        await tick();
        if (values[filter] === undefined && sent !== filter) addMenu?.focus();
    }

    const clearing = (name: string, field?: string | null) => () => {
        if (!field) return onChange(name, undefined);
        const { [field]: _, ...rest } = formFilterRecord(values[name]);
        onChange(name, Object.keys(rest).length ? rest : undefined);
    };

    function said(filter: Filter): Said[] {
        if (values[filter.name] === undefined) return [];
        const own = indicators[filter.name];
        if (own?.length)
            return own.map(({ label, removable, field }) => ({
                label,
                onRemove: removable ? clearing(filter.name, field) : null,
            }));
        const label = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
        return [{ label, onRemove: clearing(filter.name) }];
    }

    // A filter whose chips say more than its button does keeps them.
    const isShownAbove = (filter: Filter) => promoted.includes(filter) && !indicators[filter.name]?.length;

    const chips = $derived(
        filters.flatMap((filter): Chip[] => {
            const shown = said(filter).map((chip, place) => ({ ...chip, place }));
            const opened = open?.filter === filter.name ? open : null;
            const held = opened?.chip ?? (sent === filter.name ? 0 : -1);
            if (held >= shown.length) shown.push({ label: filter.label, place: held });
            return shown.map((chip) => ({
                ...chip,
                key: `${filter.name}-${chip.place}`,
                class: isShownAbove(filter) ? '@3xl/list:hidden' : undefined,
                filter,
                isAdded: opened?.added ?? false,
            }));
        }),
    );

    const addable = $derived(
        filters.filter(
            (filter) =>
                values[filter.name] === undefined &&
                open?.filter !== filter.name &&
                sent !== filter.name &&
                (isBuiltinFilter(filter) || isCustomFilter(filter)),
        ),
    );

    function add(name: string) {
        if (filters.some((filter) => filter.name === name && isOnOff(filter))) onChange(name, '1');
        else open = { filter: name, chip: 0, added: true };
    }

    function change({ name }: Filter, value: FilterValue | undefined) {
        sent = value !== undefined && values[name] === undefined ? name : null;
        onChange(name, value);
    }

    function reset(event: MouseEvent) {
        focusList((event.currentTarget as HTMLElement).closest<HTMLElement>('[data-halogen-table]'));
        onReset();
    }
</script>

{#if chips.length}
    <FilterChips class={chips.every((chip) => chip.class) ? '@3xl/list:hidden' : undefined} {chips}>
        {#snippet editor(chip, name)}
            {#if isOnOff(chip.filter)}
                {@render name()}
            {:else}
                <Suspense>
                    <QuickFilter
                        filter={chip.filter}
                        value={values[chip.filter.name]}
                        labels={labels[chip.filter.name] ?? {}}
                        form={forms?.[chip.filter.name]}
                        {optionsUrl}
                        label={chip.label}
                        defaultOpen={chip.isAdded}
                        onChange={(value) => change(chip.filter, value)}
                        onOpenChange={(opens) =>
                            opens && (open = { filter: chip.filter.name, chip: chip.place, added: false })
                        }
                        onOpenChangeComplete={(opens) => !opens && close(chip.filter.name)}
                    >
                        {#snippet trigger({ props })}
                            <Button class="-ms-1.5 min-w-0 px-1.5 font-normal" variant="ghost" size="xs" {...props}>
                                <span class="truncate">{chip.label}</span>
                            </Button>
                        {/snippet}
                    </QuickFilter>
                    {#snippet fallback()}
                        <Button class="-ms-1.5 min-w-0 px-1.5 font-normal" variant="ghost" size="xs" disabled>
                            <span class="truncate">{chip.label}</span>
                        </Button>
                    {/snippet}
                </Suspense>
            {/if}
        {/snippet}
        {#if addable.length > 0}
            <AddFilterMenu bind:this={addMenu} filters={addable} movesFocus={(filter) => !isOnOff(filter)} onAdd={add}>
                {#snippet trigger({ props, children })}
                    <Button class="text-muted-foreground pointer-coarse:h-9" variant="ghost" size="xs" {...props}>
                        {@render children()}
                    </Button>
                {/snippet}
            </AddFilterMenu>
        {/if}
        <Button class="h-6 px-1 pointer-coarse:h-9" variant="link" size="sm" onclick={reset}>
            {t('table.filters.reset')}
        </Button>
    </FilterChips>
{/if}
