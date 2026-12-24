<script setup lang="ts">
import { PopoverDescription as PopoverDescriptionPrimitive } from '@ui-sdk/vue/popover';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{
    class?: HTMLAttributes['class'];
}>();

const classes = 'text-muted-foreground';
</script>

<template>
    <PopoverDescriptionPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope"><slot :name="slot" v-bind="scope ?? {}" /></template>
    </PopoverDescriptionPrimitive>
</template>
