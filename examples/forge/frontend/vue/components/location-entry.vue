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
        :zoom="component.props.zoom"
        :open-map="component.props.openMap"
        :no-location="component.props.noLocation"
    />
</template>
