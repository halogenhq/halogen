<script setup lang="ts">
import { computed, provide } from 'vue';
import { FILE_PROPS } from '@/components/files/file-refresh';

const { value } = defineProps<{ value: readonly string[] | null }>();
provide(
    FILE_PROPS,
    computed(() => value),
);
</script>

<template>
    <slot />
</template>
