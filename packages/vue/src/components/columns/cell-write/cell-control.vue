<script setup lang="ts">
import { cn } from '@/lib/cn';

// A control that `fills` its cell takes a width that the column sets, or its own in a column that its content sizes. In
// a card, its text stands on its label's line.
const { error, fills } = defineProps<{ error: string | undefined; fills?: boolean }>();
</script>

<template>
    <span
        :class="
            cn(
                'inline-flex max-w-full min-h-lh min-w-0 flex-col justify-center gap-1 align-top',
                fills && 'in-[dd]:align-baseline group-[:not([data-fluid])]/cell:w-full',
            )
        "
    >
        <slot />
        <span v-if="error" role="alert" class="text-xs text-destructive">{{ error }}</span>
    </span>
</template>
