<script setup lang="ts">
import { cn } from '@/lib/cn';

defineProps<{ isToday: boolean }>();
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1 text-sm tabular-nums',
                isToday && 'bg-primary font-medium text-primary-foreground',
            )
        "
        ><slot
    /></span>
</template>
