<script setup lang="ts">
import type { ImagePrime } from '@halogenhq/core';
import { cn } from '@/lib/cn';

// Screen readers pass over a decorative one.
defineProps<{ component: ImagePrime }>();
</script>

<template>
    <!-- A height alone gives the width by the image's proportions, which a narrow place keeps too. -->
    <img
        :src="component.url"
        :alt="component.alt ?? ''"
        :width="component.imageWidth ?? undefined"
        :height="component.imageHeight ?? undefined"
        loading="lazy"
        :class="
            cn(
                'max-w-full rounded-md',
                component.imageHeight ? 'object-contain' : 'h-auto',
                !component.imageWidth && (component.imageHeight ? 'w-auto' : 'w-full'),
            )
        "
    />
</template>
