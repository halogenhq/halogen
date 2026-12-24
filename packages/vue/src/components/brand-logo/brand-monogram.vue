<script setup lang="ts">
import { initials, type Panel } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

// Hidden from assistive technology, as the name beside it says what its initials do.
const { panel, class: className } = defineProps<{ panel: Panel; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <span
        aria-hidden="true"
        :class="
            cn(
                'grid size-6 shrink-0 place-items-center rounded-lg bg-foreground text-xs font-semibold tracking-tight text-card',
                className,
            )
        "
        >{{ initials(panel.brandName) }}</span
    >
</template>
