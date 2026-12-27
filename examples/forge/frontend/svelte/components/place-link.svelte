<script lang="ts">
    import type { Location } from '../../../schemas/next-meetup.schema';

    let { location, openMap }: { location: Location; openMap: string } = $props();
</script>

<a
    href="https://www.openstreetmap.org/?mlat={location.lat}&mlon={location.lng}#map=15/{location.lat}/{location.lng}"
    target="_blank"
    rel="noreferrer"
    class="relative hit-area underline underline-offset-4"
>
    {openMap.replace(':place', `${location.lat.toFixed(4)}, ${location.lng.toFixed(4)}`)}
</a>
