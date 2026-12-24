<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton';
</script>

<template>
    <div aria-hidden="true" class="flex flex-col gap-4">
        <Skeleton class="h-8 pointer-coarse:h-11" />
        <Skeleton class="min-h-40" />
    </div>
</template>
