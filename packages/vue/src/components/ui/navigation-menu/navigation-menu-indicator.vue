<script setup lang="ts">
import { NavigationMenuIndicator as NavigationMenuIndicatorPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'top-full z-1 flex h-1.5 items-end justify-center overflow-hidden data-[state=hidden]:animate-out data-[state=hidden]:fade-out data-[state=visible]:animate-in data-[state=visible]:fade-in';
</script>

<template>
    <NavigationMenuIndicatorPrimitive :class="cn(classes, className)">
        <div class="relative top-[60%] h-2 w-2 rotate-45 rounded-ss-sm bg-border shadow-md" />
    </NavigationMenuIndicatorPrimitive>
</template>
