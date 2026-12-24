<script setup lang="ts">
import { ToastTitle as ToastTitlePrimitive } from '@ui-sdk/vue/toast';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = ['text-sm font-medium'];
</script>

<template>
    <ToastTitlePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ToastTitlePrimitive>
</template>
