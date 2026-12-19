<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'border-t bg-muted/50 font-medium [&>tr]:last:border-b-0';
</script>

<template>
    <tfoot data-slot="table-footer" :class="cn(classes, className)">
        <slot />
    </tfoot>
</template>
