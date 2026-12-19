<script setup lang="ts">
import { MenuGroupLabel as DropdownMenuLabelPrimitive } from '@ui-sdk/vue/menu';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'px-1.5 py-1 text-xs font-medium text-muted-foreground data-inset:ps-7';
</script>

<template>
    <DropdownMenuLabelPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </DropdownMenuLabelPrimitive>
</template>
