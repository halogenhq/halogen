<script setup lang="ts">
import type { NavigationBadge } from '@halogenhq/core';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

// What the count counts is its tooltip, which assistive technology reads with the item.
const { badge } = defineProps<{ badge: NavigationBadge }>();
</script>

<template>
    <template v-if="!badge.tooltip">{{ badge.label }}</template>
    <Tooltip v-else>
        <!-- An image, which may have a name: a plain element may not. -->
        <TooltipTrigger :aria-label="`${badge.label} ${badge.tooltip}`">
            <template #render="{ props, children }">
                <span v-bind="props" role="img" class="pointer-events-auto"><component :is="children" /></span>
            </template>
            {{ badge.label }}<span class="sr-only">{{ badge.tooltip }}</span>
        </TooltipTrigger>
        <TooltipContent side="inline-end">{{ badge.tooltip }}</TooltipContent>
    </Tooltip>
</template>
