<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';

    type PackingLineData = { pending: number; processing: number };

    let { props }: CustomWidgetProps<PackingLineData> = $props();
</script>

<p>{props.pending} waiting, {props.processing} on the packing table</p>
