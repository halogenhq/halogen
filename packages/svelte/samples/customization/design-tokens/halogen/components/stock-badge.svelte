<script lang="ts">
    import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

    let { props, value }: CustomColumnProps<{ color: Color }, number> = $props();
</script>

<span class={colorClass(props.color, 'subtle')}>{value ?? 0} in stock</span>
