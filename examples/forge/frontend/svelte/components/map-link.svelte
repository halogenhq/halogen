<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { Location } from '../../../schemas/location.schema';

    // A link to the map at `location`, at `zoom`, in a new tab.
    let { location, zoom, children }: { location: Location; zoom: number; children: Snippet } = $props();
</script>

<a
    href="https://www.openstreetmap.org/?mlat={location.lat}&mlon={location.lng}#map={zoom}/{location.lat}/{location.lng}"
    target="_blank"
    rel="noreferrer"
    class="relative hit-area underline underline-offset-4"
>
    {@render children()}
</a>
