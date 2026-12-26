<script setup lang="ts">
import { cn } from '@/lib/cn';

// The value alone, or with what stands beside it in the `beside` slot.
const { beside, fills } = defineProps<{ beside: boolean; fills: boolean }>();
</script>

<template>
    <div v-if="beside" class="flex min-w-0 items-start gap-1">
        <div :class="cn('min-w-0', fills && 'flex-1')"><slot /></div>
        <slot name="beside" />
    </div>
    <slot v-else />
</template>
