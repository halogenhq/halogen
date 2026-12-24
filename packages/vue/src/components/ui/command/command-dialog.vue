<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/cn';

const {
    title = 'Command Palette',
    description = 'Search for a command to run...',
    showCloseButton = false,
    class: className,
} = defineProps<{
    title?: string;
    description?: string;
    showCloseButton?: boolean;
    class?: HTMLAttributes['class'];
}>();

const classes = 'top-1/3 translate-y-0 overflow-hidden rounded-xl! p-0';
const headerClasses = 'sr-only';
</script>

<template>
    <Dialog>
        <DialogContent :class="cn(classes, className)" :show-close-button="showCloseButton">
            <DialogHeader :class="headerClasses">
                <DialogTitle>{{ title }}</DialogTitle>
                <DialogDescription>{{ description }}</DialogDescription>
            </DialogHeader>
            <slot />
        </DialogContent>
    </Dialog>
</template>
