<script setup lang="ts">
import { AlertDialogContent as AlertDialogContentPrimitive } from '@ui-sdk/vue/alert-dialog';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import AlertDialogOverlay from './alert-dialog-overlay.vue';

defineOptions({ inheritAttrs: false });

const { size = 'default', class: className } = defineProps<{
    size?: 'default' | 'sm';
    class?: HTMLAttributes['class'];
}>();

const classes =
    'group/alert-dialog-content fixed top-1/2 start-1/2 z-50 grid w-full -translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 gap-4 rounded-xl bg-popover p-4 text-popover-foreground ring-1 ring-foreground/10 duration-100 outline-none data-[size=default]:max-w-xs data-[size=sm]:max-w-xs data-[size=default]:sm:max-w-sm data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards data-closed:zoom-out-95';
</script>

<template>
    <AlertDialogOverlay />
    <AlertDialogContentPrimitive v-bind="$attrs" :data-size="size" :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </AlertDialogContentPrimitive>
</template>
