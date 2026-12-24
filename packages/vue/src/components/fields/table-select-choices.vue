<script lang="ts">
import { computed } from 'vue';
import type { ActionRunner } from '@/components/actions/action-runner';

const NO_ABILITIES = {};

// The table comes without its actions, so nothing runs.
const NO_RUNNER: ActionRunner = { run: () => {}, running: computed(() => null), modal: () => null };
</script>

<script setup lang="ts">
import { recordKey, type SelectOption, type SelectTable } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { DataTable } from '@/components/table/data-table';

const { table, loading, choices, multiple, disabledOptions } = defineProps<{
    table: SelectTable;
    loading: boolean;
    choices: SelectOption[];
    multiple: boolean;
    disabledOptions: string[];
}>();
const emit = defineEmits<{ visit: [params: ListParams]; choose: [options: SelectOption[], selected: boolean] }>();

// A click on a row chooses its record, where the list would open it.
const resource = computed(() => ({
    ...table.resource,
    table: { ...table.resource.table, recordClick: 'select' as const, selectable: false },
}));
// By the route key, which the table tells its rows by, and which isn't always the value that the select writes.
const offered = computed(
    () => new Map(table.records.data.map((record, index) => [recordKey(table.resource, record), table.options[index]])),
);
const choosable = computed(() =>
    Object.fromEntries(
        [...offered.value].flatMap(([key, option]) => (disabledOptions.includes(option.value) ? [] : [[key, []]])),
    ),
);
const selected = computed(() =>
    [...offered.value].flatMap(([key, option]) =>
        choices.some((choice) => choice.value === option.value) ? [key] : [],
    ),
);

const embedded = computed<EmbeddedTable>(() => ({
    namespace: 'select',
    prop: '',
    recordUrl: () => '',
    runnerFor: () => NO_RUNNER,
    url: '',
    runner: NO_RUNNER,
    source: { visit: (params: ListParams) => emit('visit', params), loading },
    choosing: {
        multiple,
        held: {
            selected: selected.value,
            onSelect: (keys: string[], chosen: boolean) =>
                emit(
                    'choose',
                    keys.flatMap((key) => offered.value.get(key) ?? []),
                    chosen,
                ),
        },
    },
}));
</script>

<template>
    <DataTable
        :resource="resource"
        :records="table.records"
        :can="NO_ABILITIES"
        :bulk-actions="choosable"
        :query="table.query"
        :embedded="embedded"
    />
</template>
