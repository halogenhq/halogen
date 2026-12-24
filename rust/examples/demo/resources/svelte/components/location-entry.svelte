<script lang="ts">
    import type { CustomEntryProps } from '@halogenhq/core';
    import type { Location, LocationProps } from '../../js/halogen/location.schema';
    import PlaceLink from './place-link.svelte';

    // A venue's place on its View page, as its coordinates and a link to the map.
    let { component, value }: CustomEntryProps<LocationProps, Location> = $props();
</script>

<PlaceLink
    location={value}
    zoom={component.props.zoom}
    openMap={component.props.openMap}
    noLocation={component.props.noLocation}
/>
