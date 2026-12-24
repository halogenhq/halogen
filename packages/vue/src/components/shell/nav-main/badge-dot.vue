<script setup lang="ts">
import type { NavigationBadge } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import { countTone } from './count-tone';

// The rail has no room for the count, so a dot in its tone stands for it. It is the rail's only cue, so it keeps the
// text's shade, which holds 3:1 on the rail where the warning's solid doesn't.
const { badge } = defineProps<{ badge: NavigationBadge }>();
</script>

<template>
    <span
        aria-hidden="true"
        :class="
            cn(
                'pointer-events-none absolute end-1 top-1 hidden size-2 rounded-full bg-current group-data-[collapsible=icon]:block',
                countTone(badge),
            )
        "
    />
</template>
