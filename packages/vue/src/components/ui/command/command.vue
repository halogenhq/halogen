<script setup lang="ts">
import { Command as CommandPrimitive } from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex size-full flex-col overflow-hidden rounded-xl! bg-popover p-1 text-popover-foreground';
</script>

<template>
    <CommandPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CommandPrimitive>
</template>
