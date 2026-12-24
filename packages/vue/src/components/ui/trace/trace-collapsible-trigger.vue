<script setup lang="ts">
import { ChevronRightIcon } from '@lucide/vue';
import { CollapsibleTrigger } from '@/components/ui/collapsible';
import TraceIcon from './trace-icon.vue';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes =
    'group/trace-collapsible-trigger flex w-fit max-w-full min-w-0 cursor-pointer items-center gap-1 rounded-md text-start text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 has-[[data-status=error]]:text-destructive';
</script>

<template>
    <CollapsibleTrigger data-slot="trace-collapsible-trigger" :class="cn(classes, className)"
        ><slot /><TraceIcon class="transition-transform group-aria-expanded/trace-collapsible-trigger:rotate-90"
            ><ChevronRightIcon /></TraceIcon
    ></CollapsibleTrigger>
</template>
