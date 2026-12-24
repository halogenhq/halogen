<script module lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';
    import type { ScanToShipProps } from '../scan-to-ship.schema';

    export const layout = ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    });
</script>

<script lang="ts">
    let { props }: CustomPageProps<ScanToShipProps> = $props();
</script>

<ul>
    {#each props.shipped as order (order.number)}
        <li>{order.number}</li>
    {/each}
</ul>
