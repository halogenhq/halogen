<script setup lang="ts">
import { DialogClose } from '@ui-sdk/vue/dialog';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';

const { showCloseButton = false, class: className } = defineProps<{
    showCloseButton?: boolean;
    class?: HTMLAttributes['class'];
}>();

const classes =
    '-mx-4 -mb-4 flex flex-col-reverse gap-2 rounded-b-xl border-t bg-muted/50 p-4 sm:flex-row sm:justify-end';
</script>

<template>
    <div data-slot="dialog-footer" :class="cn(classes, className)">
        <slot />
        <DialogClose v-if="showCloseButton">
            <template #render="{ props, children }"
                ><Button variant="outline" v-bind="props"><component :is="children" /></Button
            ></template>
            Close
        </DialogClose>
    </div>
</template>
