<script setup lang="ts">
import type { Align } from '@ui-sdk/core';
import { NavigationMenu as NavigationMenuPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import NavigationMenuPositioner from './navigation-menu-positioner.vue';

const { class: className, align = 'start' } = defineProps<{ class?: HTMLAttributes['class']; align?: Align }>();

const classes = 'group/navigation-menu relative flex max-w-max flex-1 items-center justify-center';
</script>

<template>
    <NavigationMenuPrimitive :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
            <NavigationMenuPositioner :align="align" />
        </template>
    </NavigationMenuPrimitive>
</template>
