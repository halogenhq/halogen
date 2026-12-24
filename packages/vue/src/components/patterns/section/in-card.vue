<script setup lang="ts">
import { computed, provide } from 'vue';
import { IN_CARD } from './context';

const { value } = defineProps<{ value: boolean }>();
provide(
    IN_CARD,
    computed(() => value),
);
</script>

<template>
    <slot />
</template>
