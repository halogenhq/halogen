<script setup lang="ts">
import { CommandEmpty as CommandEmptyPrimitive } from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'py-6 text-center text-sm not-data-empty:py-0';
</script>

<template>
    <CommandEmptyPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CommandEmptyPrimitive>
</template>
