<script setup lang="ts">
import type { Color } from '@halogenhq/core';
import { ProgressIndicator, ProgressTrack } from '@/components/ui/progress';
import { barStyle } from './bar-style';

// The bar alone, inside a progress that names it.
const { color } = defineProps<{ color?: Color }>();
</script>

<template>
    <ProgressTrack :style="barStyle(color)"><ProgressIndicator /></ProgressTrack>
</template>
