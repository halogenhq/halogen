<script lang="ts">
    import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

    let { column, value }: CustomColumnProps<{ color: Color }, number> = $props();
</script>

<span class={colorClass(column.props.color, 'subtle')}>{value ?? 0} in stock</span>
