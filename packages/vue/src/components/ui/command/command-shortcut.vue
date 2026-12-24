<script setup lang="ts">
import { CommandShortcut as CommandShortcutPrimitive } from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'ms-auto text-xs tracking-widest text-muted-foreground group-data-highlighted/command-item:text-foreground group-data-selected/command-item:text-foreground';
</script>

<template>
    <CommandShortcutPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </CommandShortcutPrimitive>
</template>
