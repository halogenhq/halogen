<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { DialogClose as DialogClosePrimitive, DialogContent as DialogContentPrimitive } from '@ui-sdk/vue/dialog';
import type { HTMLAttributes } from 'vue';
import Button from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import DialogOverlay from './dialog-overlay.vue';

defineOptions({ inheritAttrs: false });

const { class: className, showCloseButton = true } = defineProps<{
    class?: HTMLAttributes['class'];
    showCloseButton?: boolean;
}>();
const t = useTranslator();

const classes =
    'fixed top-1/2 start-1/2 grid w-full max-w-[calc(100%-2rem)] -translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground ring-1 ring-foreground/10 duration-100 outline-none sm:max-w-sm data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards data-closed:zoom-out-95';
</script>

<template>
    <DialogOverlay />
    <DialogContentPrimitive v-bind="$attrs" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
            <DialogClosePrimitive v-if="showCloseButton">
                <template #render="{ props, children }">
                    <Button variant="ghost" class="absolute top-2 end-2" size="icon-sm" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <XIcon aria-hidden="true" />
                <span class="sr-only">{{ t('layout.close') }}</span>
            </DialogClosePrimitive>
        </template>
    </DialogContentPrimitive>
</template>
