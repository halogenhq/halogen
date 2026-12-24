<script setup lang="ts">
import { CommandList as CommandListPrimitive } from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'no-scrollbar max-h-72 scroll-py-1 overflow-x-hidden overflow-y-auto outline-none';
</script>

<template>
    <CommandListPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CommandListPrimitive>
</template>
