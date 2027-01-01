<script lang="ts">
    import { defaultLayout, type SortLevel, type TableDensity } from '@halogenhq/core';
    import { defaultLevels, levelParam, showsDays, sortChoices } from '@halogenhq/core/table';
    import type { Snippet } from 'svelte';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { ColumnManager } from '@/components/table/column-manager';
    import ListLayoutSwitch from '@/components/table/list-layout-switch.svelte';
    import { PopoverTitle } from '@/components/ui/popover';
    import { useTranslator } from '@/lib/i18n';
    import LabelledSelect from './labelled-select.svelte';
    import type { DisplayProps } from './props';

    // In a popover, or in a bottom sheet on a phone.
    let {
        table,
        columns,
        sort,
        listLayout,
        hasLayouts,
        group,
        columnManager,
        onSort,
        onListLayout,
        onGroup,
        viewsMenu,
    }: DisplayProps & {
        // The saved views' menu, on a phone.
        viewsMenu?: Snippet;
    } = $props();

    const t = useTranslator();
    const density = $props.id();
    const isSortable = $derived(!showsDays(listLayout) && columns.some((column) => column.sortable));
    // A sort of several levels that the headers made shows as a choice of its own.
    const sorts = $derived(sortChoices(columns, sort, defaultLevels(table), t, table.columns));
    const levels = $derived(
        (table.groups ?? []).flatMap((spec) =>
            [false, true].map((descending): { level: SortLevel; label: string } => ({
                level: { name: spec.name, descending },
                label: t(descending ? 'table.sort.descending' : 'table.sort.ascending', { label: spec.label }),
            })),
        ),
    );
    const groups = $derived([
        { value: '', label: t('table.group.none') },
        ...levels.map(({ level, label }) => ({ value: levelParam(level), label })),
    ]);
    const groupBy = (next: string) => onGroup(levels.find(({ level }) => levelParam(level) === next)?.level ?? null);
</script>

<div class="flex flex-col gap-4">
    <PopoverTitle class="text-base font-medium">{t('table.display')}</PopoverTitle>
    {#if hasLayouts}
        <div class="@2xl/list:hidden"><ListLayoutSwitch {table} layout={listLayout} onLayout={onListLayout} /></div>
    {/if}
    {#if isSortable}
        <LabelledSelect
            label={t('table.sort.label')}
            items={sorts.choices}
            bind:value={() => sorts.value, (next) => onSort(next || undefined)}
        />
    {/if}
    {#if table.groups?.length && !listLayout}
        <LabelledSelect
            label={t('table.group.label')}
            items={groups}
            bind:value={() => (group ? levelParam(group) : ''), groupBy}
        />
    {/if}
    {@render viewsMenu?.()}
    {#if columnManager}
        {#if listLayout !== 'board'}
            <div class="flex flex-col gap-2">
                <span class="text-sm font-medium" id={density}>{t('table.layout.density')}</span>
                <Segmented
                    class="w-full"
                    aria-labelledby={density}
                    bind:value={
                        () => columnManager.layout.density,
                        (next) => columnManager.onLayout({ ...columnManager.layout, density: next as TableDensity })
                    }
                >
                    <Segment class="flex-1" value="compact">{t('table.layout.compact')}</Segment>
                    <Segment class="flex-1" value="comfortable">{t('table.layout.comfortable')}</Segment>
                </Segmented>
            </div>
        {/if}
        <ColumnManager
            {...columnManager}
            columns={table.columns}
            defaultLayout={defaultLayout(table.columns, table.density ?? undefined)}
        />
    {/if}
</div>
