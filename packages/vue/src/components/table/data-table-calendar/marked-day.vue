<script setup lang="ts">
import { colorClass, type Color } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import DayNumber from './day-number.vue';

// The most dots that a day of a narrow month has the room for.
const DOTS = 3;

// A day of a month that has no room for its records' titles, with a dot for each.
defineProps<{ number: string; isToday: boolean; count: number; color: Color }>();
</script>

<template>
    <DayNumber :is-today="isToday">{{ number }}</DayNumber>
    <span class="flex h-2 items-center gap-1">
        <span
            v-for="dot in Math.min(count, DOTS)"
            :key="dot"
            data-dot=""
            :class="cn('size-2 rounded-full', colorClass(color, 'mark'))"
        />
    </span>
</template>
