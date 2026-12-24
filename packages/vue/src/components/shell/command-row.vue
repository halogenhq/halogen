<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { CommandItem } from '@/components/ui/command';
import { cn } from '@/lib/cn';

// The registry keeps the room of its check on every row, which would hold the details off the row's end.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'min-h-9 gap-3 px-3 pointer-coarse:min-h-11 not-data-[checked=true]:[&>svg:last-child]:hidden [&>svg:first-child]:text-muted-foreground';
</script>

<template>
    <CommandItem :class="cn(classes, className)"><slot /></CommandItem>
</template>
