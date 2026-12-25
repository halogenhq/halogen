<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';
    import type { Location, LocationProps } from '../../../schemas/location.schema';
    import MapLink from './map-link.svelte';

    // A venue's coordinates in the table, as a link to the map.
    let { props, value }: CustomColumnProps<LocationProps, Location> = $props();
</script>

{#if value}
    <MapLink location={value} zoom={props.zoom}>{value.lat.toFixed(4)}, {value.lng.toFixed(4)}</MapLink>
{:else}
    <span class="text-muted-foreground">—</span>
{/if}
