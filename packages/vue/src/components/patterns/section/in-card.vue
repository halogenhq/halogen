<script setup lang="ts">
import { computed, provide } from 'vue';
import { IN_CARD, type CardAround } from './context';

const { value } = defineProps<{ value: CardAround }>();
provide(
    IN_CARD,
    computed(() => value),
);
</script>

<template>
    <slot />
</template>
