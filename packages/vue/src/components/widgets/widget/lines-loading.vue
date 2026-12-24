<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton';

defineProps<{ label: string; heading?: string | null }>();
</script>

<template>
    <div role="status" :aria-label="label" class="flex flex-col gap-2">
        <h2 v-if="heading" class="text-base font-medium">{{ heading }}</h2>
        <Skeleton v-else class="h-6 w-1/3" />
        <Skeleton class="h-48" />
    </div>
</template>
