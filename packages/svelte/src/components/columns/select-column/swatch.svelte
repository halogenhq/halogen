<script lang="ts">
    import { chartColor, type Color } from '@halogenhq/core';

    let { color }: { color: Color | undefined } = $props();
</script>

{#if color}
    <span aria-hidden="true" class="size-2 shrink-0 rounded-[2px]" style:background={chartColor(color, 0)}></span>
{/if}
