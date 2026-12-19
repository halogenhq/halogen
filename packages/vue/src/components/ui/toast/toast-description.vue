<script setup lang="ts">
import { ToastDescription as ToastDescriptionPrimitive } from '@ui-sdk/vue/toast';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = ['text-sm text-muted-foreground'];
</script>

<template>
    <ToastDescriptionPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ToastDescriptionPrimitive>
</template>
