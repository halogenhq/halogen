<script setup lang="ts">
import type { NavigationBadge } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import BadgeLabel from './badge-label.vue';
import { countTone } from './count-tone';

// A navigation item's count outside the sidebar's own badge: in a menu, the top navigation or a sub-navigation.
const { badge } = defineProps<{ badge: NavigationBadge }>();
</script>

<template>
    <span :class="cn('text-xs font-medium tabular-nums', countTone(badge, 'text-muted-foreground'))"
        ><BadgeLabel :badge="badge"
    /></span>
</template>
