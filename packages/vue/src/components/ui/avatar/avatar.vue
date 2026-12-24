<script setup lang="ts">
import { Avatar as AvatarPrimitive } from '@ui-sdk/vue/avatar';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { size = 'default', class: className } = defineProps<{
    size?: 'default' | 'sm' | 'lg';
    class?: HTMLAttributes['class'];
}>();

const classes =
    'group/avatar relative flex size-8 shrink-0 rounded-full select-none after:absolute after:inset-0 after:rounded-full after:border after:border-border after:mix-blend-darken data-[size=lg]:size-10 data-[size=sm]:size-6 dark:after:mix-blend-lighten';
</script>

<template>
    <AvatarPrimitive :data-size="size" :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </AvatarPrimitive>
</template>
