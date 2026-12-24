<script setup lang="ts">
import { NavigationMenuList as NavigationMenuListPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'group flex flex-1 list-none items-center justify-center gap-0';
</script>

<template>
    <NavigationMenuListPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </NavigationMenuListPrimitive>
</template>
