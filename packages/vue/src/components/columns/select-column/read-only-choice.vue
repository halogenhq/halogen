<script setup lang="ts">
import type { Color } from '@halogenhq/core';
import Swatch from './swatch.vue';

// A cell that the user can't change reads as its choice, not as a select that does nothing.
const { label, swatch } = defineProps<{ label: string; swatch: Color | undefined }>();
</script>

<template>
    <span class="flex min-w-0 items-center gap-1.5">
        <Swatch :color="swatch" />
        <span class="truncate">{{ label }}</span>
    </span>
</template>
