<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { TableFooter } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import DataTableSummaryRow from './data-table-summary-row.vue';
import type { FooterSummaries, SummaryCell } from './summaries';

defineProps<{
    cells: SummaryCell[];
    schemaColumns: Map<string, Column>;
    summaries: FooterSummaries;
    label: string;
}>();
const t = useTranslator();
</script>

<template>
    <TableFooter class="bg-card">
        <DataTableSummaryRow
            v-if="summaries.page"
            :cells="cells"
            :schema-columns="schemaColumns"
            :heading="t('table.summary.page')"
            :values="summaries.page"
        />
        <DataTableSummaryRow
            v-if="summaries.all !== null"
            :cells="cells"
            :schema-columns="schemaColumns"
            :heading="t('table.summary.all', { label })"
            :values="summaries.all"
        />
    </TableFooter>
</template>
