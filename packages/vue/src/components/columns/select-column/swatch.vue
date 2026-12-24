<script setup lang="ts">
import { chartColor, type Color } from '@halogenhq/core';

const { color } = defineProps<{ color: Color | undefined }>();
</script>

<template>
    <span
        v-if="color"
        aria-hidden="true"
        class="size-2 shrink-0 rounded-[2px]"
        :style="{ background: chartColor(color, 0) }"
    />
</template>
