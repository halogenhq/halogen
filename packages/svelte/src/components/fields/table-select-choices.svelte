<script module lang="ts">
    import type { ActionRunner } from '@/components/actions/action-runner';

    const NO_ABILITIES = {};

    // The table comes without its actions, so nothing runs.
    const NO_RUNNER = { run: () => {}, running: null } as unknown as ActionRunner;
</script>

<script lang="ts">
    import { recordKey, type SelectOption, type SelectTable } from '@halogenhq/core';
    import type { ListParams } from '@halogenhq/core/table';
    import DataTable from '@/components/table/data-table.svelte';
    import type { EmbeddedTable } from '@/components/table/data-table-props';

    let {
        table,
        loading,
        choices,
        multiple,
        disabledOptions,
        onVisit,
        onChoose,
    }: {
        table: SelectTable;
        loading: boolean;
        choices: SelectOption[];
        multiple: boolean;
        disabledOptions: string[];
        onVisit: (params: ListParams) => void;
        onChoose: (options: SelectOption[], selected: boolean) => void;
    } = $props();

    // A click on a row chooses its record, where the list would open it.
    const resource = $derived({
        ...table.resource,
        table: { ...table.resource.table, recordClick: 'select' as const, selectable: false },
    });
    // By the route key, which the table tells its rows by, and which isn't always the value that the select writes.
    const offered = $derived(
        new Map(table.records.data.map((record, index) => [recordKey(table.resource, record), table.options[index]])),
    );
    const choosable = $derived(
        Object.fromEntries(
            [...offered].flatMap(([key, option]) => (disabledOptions.includes(option.value) ? [] : [[key, []]])),
        ),
    );
    const selected = $derived(
        [...offered].flatMap(([key, option]) => (choices.some((choice) => choice.value === option.value) ? [key] : [])),
    );

    const embedded = $derived<EmbeddedTable>({
        namespace: 'select',
        prop: '',
        recordUrl: () => '',
        runnerFor: () => NO_RUNNER,
        url: '',
        runner: NO_RUNNER,
        source: { visit: onVisit, loading },
        choosing: {
            multiple,
            held: {
                selected,
                onSelect: (keys: string[], isChosen: boolean) =>
                    onChoose(
                        keys.flatMap((key) => offered.get(key) ?? []),
                        isChosen,
                    ),
            },
        },
    });
</script>

<DataTable
    {resource}
    records={table.records}
    can={NO_ABILITIES}
    bulkActions={choosable}
    query={table.query}
    {embedded}
/>
