<script lang="ts">
    import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
    import ListTable from '@/components/table/list-table.svelte';
    import { clientTable } from '@/lib/client-table-features';

    let props: ListProps & DataTableSlots = $props();
</script>

<ListTable {...props} client={clientTable} />
