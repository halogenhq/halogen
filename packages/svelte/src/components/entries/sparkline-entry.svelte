<script lang="ts">
    import type { SparklineEntry } from '@halogenhq/core';
    import { SparklineFigure } from '@/components/columns/sparkline-column';

    let { component, value }: { component: SparklineEntry; value: unknown } = $props();
</script>

<div class="flex text-sm text-foreground">
    <SparklineFigure {value} color={component.color} placeholder={component.placeholder} class="w-48" />
</div>
