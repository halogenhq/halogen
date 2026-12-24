<script setup lang="ts">
import { Tabs as TabsPrimitive, type TabsOrientation } from '@ui-sdk/vue/tabs';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { orientation = 'horizontal', class: className } = defineProps<{
    orientation?: TabsOrientation;
    class?: HTMLAttributes['class'];
}>();

const classes = 'group/tabs flex gap-2 data-horizontal:flex-col';
</script>

<template>
    <TabsPrimitive :orientation="orientation" :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </TabsPrimitive>
</template>
