<script setup lang="ts">
import type { Location } from '../../../schemas/location.schema';

// A link to the map at `location`, at `zoom`, in a new tab.
defineProps<{ location: Location; zoom: number }>();
</script>

<template>
    <a
        :href="`https://www.openstreetmap.org/?mlat=${location.lat}&mlon=${location.lng}#map=${zoom}/${location.lat}/${location.lng}`"
        target="_blank"
        rel="noreferrer"
        class="relative hit-area underline underline-offset-4"
    >
        <slot />
    </a>
</template>
