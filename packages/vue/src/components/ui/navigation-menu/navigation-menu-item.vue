<script setup lang="ts">
import { NavigationMenuItem as NavigationMenuItemPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'relative';
</script>

<template>
    <NavigationMenuItemPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </NavigationMenuItemPrimitive>
</template>
