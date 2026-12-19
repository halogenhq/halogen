<script setup lang="ts">
import { Separator as SeparatorPrimitive, type SeparatorOrientation } from '@ui-sdk/vue/separator';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { orientation = 'horizontal', class: className } = defineProps<{
    orientation?: SeparatorOrientation;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'shrink-0 bg-border data-horizontal:h-px data-horizontal:w-full data-vertical:w-px data-vertical:self-stretch';
</script>

<template>
    <SeparatorPrimitive :orientation="orientation" :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SeparatorPrimitive>
</template>
