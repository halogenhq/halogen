<script lang="ts">
    import type { CustomEntryProps } from '@halogenhq/core';
    import type { Location, LocationProps } from '../../../schemas/location.schema';
    import PlaceLink from './place-link.svelte';

    // A venue's place on its View page, as its coordinates and a link to the map.
    let { props, value }: CustomEntryProps<LocationProps, Location> = $props();
</script>

<PlaceLink
    location={value}
    zoom={props.zoom}
    openMap={props.openMap}
    noLocation={props.noLocation}
/>
