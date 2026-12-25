<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton';

// A control's that draws its label inside its box.
defineProps<{ label: string }>();
</script>

<template>
    <Skeleton
        class="flex h-8 pointer-coarse:h-11 items-center rounded-lg ps-2 pe-37 text-sm font-medium whitespace-nowrap"
    >
        {{ label }}
    </Skeleton>
</template>
