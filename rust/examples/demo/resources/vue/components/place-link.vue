<script setup lang="ts">
import { computed } from 'vue';
import type { Location } from '../../js/halogen/location.schema';
import MapLink from './map-link.vue';

// The link to the map at `location`, at `zoom`, or `noLocation` when there is none, in the reader's words: `openMap` names
// the link, with its `:place`.
const { location, openMap } = defineProps<{
    location: Location | null;
    zoom: number;
    openMap: string;
    noLocation?: string;
}>();

const label = computed(
    () => location && openMap.replace(':place', `${location.lat.toFixed(4)}, ${location.lng.toFixed(4)}`),
);
</script>

<template>
    <MapLink v-if="location" :location="location" :zoom="zoom">{{ label }}</MapLink>
    <span v-else class="text-muted-foreground">{{ noLocation }}</span>
</template>
