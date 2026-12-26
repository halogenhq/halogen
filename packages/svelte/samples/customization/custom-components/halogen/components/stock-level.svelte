<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';
    import type { StockLevelProps, StockLevelValue } from '../stock-level.schema';

    let { props, value }: CustomColumnProps<StockLevelProps, StockLevelValue> = $props();
    const units = $derived(value ?? 0);
</script>

<meter aria-label="{units} units" value={units} max={props.fullAt} low={props.reorderAt} optimum={props.fullAt}></meter>
