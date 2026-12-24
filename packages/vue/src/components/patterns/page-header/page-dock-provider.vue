<script setup lang="ts">
import { computed, provide, ref, shallowRef } from 'vue';
import { PAGE_DOCK } from './context';

// Around the header and the page, which share a phone's bar.
const holds = ref(0);
provide(PAGE_DOCK, {
    slot: shallowRef(null),
    region: shallowRef(null),
    isDocked: computed(() => holds.value > 0),
    hold: () => {
        holds.value++;
        return () => holds.value--;
    },
});
</script>

<template>
    <slot />
</template>
