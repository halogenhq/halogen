<script setup lang="ts">
import { useAttrs, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const attrs = useAttrs();

const classes = 'transition-colors hover:text-foreground';
// A function and not a computed: a computed that spreads no attributes tracks none, and misses the first one added.
const bound = () => ({ 'data-slot': 'breadcrumb-link', ...attrs, class: cn(classes, className) });
</script>

<template>
    <slot v-if="$slots.render" name="render" :props="bound()" />
    <a v-else v-bind="bound()"><slot /></a>
</template>
