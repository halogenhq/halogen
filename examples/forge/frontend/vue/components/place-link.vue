<script setup lang="ts">
import { computed } from 'vue';
import type { Location } from '../../../schemas/next-meetup.schema';

const { location, openMap } = defineProps<{ location: Location; openMap: string }>();

const label = computed(() => openMap.replace(':place', `${location.lat.toFixed(4)}, ${location.lng.toFixed(4)}`));
</script>

<template>
    <a
        :href="`https://www.openstreetmap.org/?mlat=${location.lat}&mlon=${location.lng}#map=15/${location.lat}/${location.lng}`"
        target="_blank"
        rel="noreferrer"
        class="relative hit-area underline underline-offset-4"
    >
        {{ label }}
    </a>
</template>
