<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';

    type PackingLineData = { pending: number; processing: number };

    let { data }: CustomWidgetProps<PackingLineData> = $props();
</script>

<p>{data.pending} waiting, {data.processing} on the packing table</p>
