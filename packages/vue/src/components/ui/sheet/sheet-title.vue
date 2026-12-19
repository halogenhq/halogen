<script setup lang="ts">
import { DialogTitle as SheetTitlePrimitive } from '@ui-sdk/vue/dialog';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'text-base font-medium text-foreground';
</script>

<template>
    <SheetTitlePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SheetTitlePrimitive>
</template>
