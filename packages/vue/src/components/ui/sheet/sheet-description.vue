<script setup lang="ts">
import { DialogDescription as SheetDescriptionPrimitive } from '@ui-sdk/vue/dialog';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'text-sm text-muted-foreground';
</script>

<template>
    <SheetDescriptionPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SheetDescriptionPrimitive>
</template>
