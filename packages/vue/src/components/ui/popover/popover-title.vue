<script setup lang="ts">
import { PopoverTitle as PopoverTitlePrimitive } from '@ui-sdk/vue/popover';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'font-medium';
</script>

<template>
    <PopoverTitlePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </PopoverTitlePrimitive>
</template>
