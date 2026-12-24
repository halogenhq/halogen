<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton';

// As high as the menu's trigger, so that what follows it doesn't move as it arrives (UX-062).
defineProps<{ placement: 'sidebar' | 'topbar' }>();
</script>

<template>
    <Skeleton
        :class="placement === 'sidebar' ? 'h-12 w-full group-data-[collapsible=icon]:size-8' : 'h-10 w-40 shrink-0'"
    />
</template>
