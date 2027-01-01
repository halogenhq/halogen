<script setup lang="ts">
import { colorClass, type Color } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import DayNumber from './day-number.vue';

// A day of a month that has no room for its records' titles, with a dot for each.
defineProps<{ number: string; isToday: boolean; colors: Color[] }>();
</script>

<template>
    <DayNumber :is-today="isToday">{{ number }}</DayNumber>
    <span class="flex h-2 items-center gap-1">
        <span
            v-for="(color, index) in colors"
            :key="index"
            data-dot=""
            :class="cn('size-2 rounded-full', colorClass(color, 'mark'))"
        />
    </span>
</template>
