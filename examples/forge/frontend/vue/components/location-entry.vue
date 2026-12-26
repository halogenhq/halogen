<script setup lang="ts">
import type { CustomEntryProps } from '@halogenhq/core';
import type { Location, LocationProps } from '../../../schemas/location.schema';
import PlaceLink from './place-link.vue';

// A venue's place on its View page, as its coordinates and a link to the map.
defineProps<CustomEntryProps<LocationProps, Location>>();
</script>

<template>
    <PlaceLink
        :location="value"
        :zoom="props.zoom"
        :open-map="props.openMap"
        :no-location="props.noLocation"
    />
</template>
