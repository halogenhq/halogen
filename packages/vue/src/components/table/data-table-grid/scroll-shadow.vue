<script setup lang="ts">
import { cn } from '@/lib/cn';

// At a side of a table without pinned columns there, while columns are scrolled out of view past it.
defineProps<{ side: 'start' | 'end' }>();
</script>

<template>
    <div
        aria-hidden="true"
        :class="
            cn(
                'pointer-events-none absolute inset-y-0 z-4 w-3 opacity-0 transition-opacity duration-100 print:hidden',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-black/10 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-black/10 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )
        "
    />
</template>
