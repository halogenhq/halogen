<script setup lang="ts">
import { inject } from 'vue';
import { PAGE_DOCK } from './context';

// The end of the page's main region, which takes the bar of its actions.
const dock = inject(PAGE_DOCK, null);
const setRegion = (element: unknown) => {
    if (dock) dock.region.value = element as HTMLElement | null;
};
</script>

<template>
    <div :ref="setRegion" class="contents" />
</template>
