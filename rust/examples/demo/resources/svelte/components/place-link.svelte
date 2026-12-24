<script lang="ts">
    import type { Location } from '../../js/halogen/location.schema';
    import MapLink from './map-link.svelte';

    // The link to the map at `location`, at `zoom`, or `noLocation` when there is none, in the reader's words: `openMap`
    // names the link, with its `:place`.
    let {
        location,
        zoom,
        openMap,
        noLocation,
    }: {
        location: Location | null;
        zoom: number;
        openMap: string;
        noLocation?: string;
    } = $props();
</script>

{#if location}
    <MapLink {location} {zoom}>
        {openMap.replace(':place', `${location.lat.toFixed(4)}, ${location.lng.toFixed(4)}`)}
    </MapLink>
{:else}
    <span class="text-muted-foreground">{noLocation}</span>
{/if}
