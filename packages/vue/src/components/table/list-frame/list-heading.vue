<script setup lang="ts">
import type { HeadingLevel } from './context';

const { level = 'h2' } = defineProps<{ heading?: string | null; description?: string | null; level?: HeadingLevel }>();
</script>

<template>
    <component :is="level" v-if="heading" class="text-base font-medium">{{ heading }}</component>
    <p v-if="description" class="text-sm text-muted-foreground">{{ description }}</p>
</template>
