<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { CollapsibleContent } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'h-(--collapsible-panel-height) min-w-0 overflow-hidden transition-[height] duration-200 data-ending-style:h-0 data-starting-style:h-0';
const innerClasses =
    'mt-2 mb-1 ms-[calc(--spacing(2)-1px)] min-w-0 border-s pe-1 ps-4 leading-relaxed wrap-break-word text-muted-foreground';
</script>

<template>
    <CollapsibleContent data-slot="trace-collapsible-content" :class="classes">
        <div data-slot="trace-collapsible-content-inner" :class="cn(innerClasses, className)"><slot /></div>
    </CollapsibleContent>
</template>
