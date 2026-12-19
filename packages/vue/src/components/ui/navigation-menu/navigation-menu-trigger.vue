<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { NavigationMenuTrigger as NavigationMenuTriggerPrimitive } from '@ui-sdk/vue/navigation-menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { navigationMenuTriggerStyle } from '.';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = [navigationMenuTriggerStyle(), 'group'];
const chevron =
    'relative top-px ms-1 size-3 transition duration-300 group-data-popup-open/navigation-menu-trigger:rotate-180 group-data-open/navigation-menu-trigger:rotate-180';
</script>

<template>
    <NavigationMenuTriggerPrimitive :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />{{ ' ' }}<ChevronDownIcon :class="chevron" aria-hidden="true" />
        </template>
    </NavigationMenuTriggerPrimitive>
</template>
