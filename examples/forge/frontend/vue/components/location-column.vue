<script setup lang="ts">
import type { CustomColumnProps } from '@halogenhq/core';
import type { Location, LocationProps } from '../../../schemas/location.schema';
import MapLink from './map-link.vue';

// A venue's coordinates in the table, as a link to the map.
defineProps<CustomColumnProps<LocationProps, Location>>();
</script>

<template>
    <MapLink v-if="value" :location="value" :zoom="column.props.zoom">
        {{ value.lat.toFixed(4) }}, {{ value.lng.toFixed(4) }}
    </MapLink>
    <span v-else class="text-muted-foreground">—</span>
</template>
