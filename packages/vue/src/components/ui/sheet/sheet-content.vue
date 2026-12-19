<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { DialogClose as SheetClosePrimitive, DialogContent as SheetContentPrimitive } from '@ui-sdk/vue/dialog';
import type { HTMLAttributes } from 'vue';
import Button from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import SheetOverlay from './sheet-overlay.vue';

defineOptions({ inheritAttrs: false });

const {
    class: className,
    side = 'right',
    showCloseButton = true,
} = defineProps<{
    class?: HTMLAttributes['class'];
    side?: 'top' | 'right' | 'bottom' | 'left';
    showCloseButton?: boolean;
}>();
const t = useTranslator();

const classes =
    'fixed z-50 flex flex-col gap-4 bg-popover bg-clip-padding text-sm text-popover-foreground shadow-lg transition duration-200 ease-in-out data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:inset-x-0 data-[side=bottom]:bottom-0 data-[side=bottom]:h-auto data-[side=bottom]:border-t data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:inset-y-0 data-[side=left]:left-0 data-[side=left]:h-full data-[side=left]:w-3/4 data-[side=left]:border-e data-[side=left]:data-ending-style:translate-x-[-2.5rem] rtl:data-[side=left]:data-ending-style:-translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] rtl:data-[side=left]:data-starting-style:-translate-x-[-2.5rem] data-[side=right]:inset-y-0 data-[side=right]:right-0 data-[side=right]:h-full data-[side=right]:w-3/4 data-[side=right]:border-s data-[side=right]:data-ending-style:translate-x-[2.5rem] rtl:data-[side=right]:data-ending-style:-translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] rtl:data-[side=right]:data-starting-style:-translate-x-[2.5rem] data-[side=top]:inset-x-0 data-[side=top]:top-0 data-[side=top]:h-auto data-[side=top]:border-b data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem] data-[side=left]:sm:max-w-sm data-[side=right]:sm:max-w-sm';
</script>

<template>
    <SheetOverlay />
    <SheetContentPrimitive v-bind="$attrs" :data-side="side" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
            <SheetClosePrimitive v-if="showCloseButton">
                <template #render="{ props, children }">
                    <Button variant="ghost" class="absolute top-3 end-3" size="icon-sm" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <XIcon aria-hidden="true" />
                <span class="sr-only">{{ t('layout.close') }}</span>
            </SheetClosePrimitive>
        </template>
    </SheetContentPrimitive>
</template>
