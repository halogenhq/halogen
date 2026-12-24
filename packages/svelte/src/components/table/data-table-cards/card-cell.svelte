<script lang="ts">
    import type { Column, ResourceRecord } from '@halogenhq/core';
    import { DataCell } from '@/components/table/data-table-cells';

    let {
        column,
        record,
        truncate,
        withoutDescription,
    }: { column: Column; record: ResourceRecord; truncate?: boolean; withoutDescription?: boolean } = $props();
</script>

<DataCell {column} value={record[column.name]} card {truncate} {withoutDescription} />
