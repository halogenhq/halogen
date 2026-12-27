<script setup lang="ts">
import type { Component } from 'vue';
import { cn } from '@/lib/cn';

// Stands where an image would.
const { icon, text, circular } = defineProps<{ icon: Component; text: string; circular?: boolean }>();
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex shrink-0 items-center justify-center bg-muted align-middle text-muted-foreground',
                circular ? 'rounded-full' : 'rounded-sm',
            )
        "
    >
        <component :is="icon" aria-hidden="true" class="size-4" />
        <span class="sr-only">{{ text }}</span>
    </span>
</template>
