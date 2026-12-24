<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';
    import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

    let { column, value }: CustomColumnProps<StockLevelProps, StockLevelValue> = $props();
    const units = $derived(value ?? 0);
</script>

<meter
    aria-label="{units} units"
    value={units}
    max={column.props.fullAt}
    low={column.props.reorderAt}
    optimum={column.props.fullAt}
></meter>
