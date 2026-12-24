<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { ToastClose as ToastClosePrimitive } from '@ui-sdk/vue/toast';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
const classes =
    "relative shrink-0 text-muted-foreground after:absolute after:-inset-2 after:content-[''] hover:text-foreground";
</script>

<template>
    <ToastClosePrimitive aria-label="Close toast" :class="cn(classes, className)">
        <template #render="{ props }">
            <Button variant="ghost" size="icon-sm" v-bind="props">
                <slot><XIcon aria-hidden="true" /></slot>
            </Button>
        </template>
    </ToastClosePrimitive>
</template>
