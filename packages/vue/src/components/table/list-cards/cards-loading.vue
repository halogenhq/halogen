<script setup lang="ts">
import { SKELETON_ROWS } from '@/components/table/data-table-grid/skeleton';
import { useIsOnCard } from '@/components/table/list-frame';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

defineProps<{ label: string }>();
const isOnCard = useIsOnCard();
</script>

<template>
    <div role="status" :class="cn('flex flex-col gap-3', isOnCard && 'border-t p-4')">
        <span class="sr-only">{{ label }}</span>
        <Skeleton v-for="row in SKELETON_ROWS" :key="row" class="h-24 rounded-lg" />
    </div>
</template>
