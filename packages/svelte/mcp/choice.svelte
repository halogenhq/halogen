<script lang="ts">
    import { cellState, type ResourceRecord, type SelectColumn } from '@halogenhq/core';
    import { useChoice } from '@/components/columns/select-column/choice.svelte';
    import ReadOnlyChoice from '@/components/columns/select-column/read-only-choice.svelte';

    let { column, value, record }: { column: SelectColumn; value: unknown; record: ResourceRecord } = $props();

    const choice = useChoice(() => ({ column, value, record }));
    const label = $derived(
        cellState(record, column.name)?.label ??
            column.options?.find((option) => option.value === choice.chosen)?.label ??
            (choice.chosen || choice.placeholder),
    );
</script>

<ReadOnlyChoice {label} swatch={choice.swatch} />
