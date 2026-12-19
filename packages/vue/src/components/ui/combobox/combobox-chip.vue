<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import {
    ComboboxChip as ComboboxChipPrimitive,
    ComboboxChipRemove as ComboboxChipRemovePrimitive,
} from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import Button from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const {
    value,
    showRemove = true,
    class: className,
} = defineProps<{
    value: unknown;
    showRemove?: boolean;
    class?: HTMLAttributes['class'];
}>();
const t = useTranslator();

const classes =
    'flex h-[calc(--spacing(5.25))] w-fit items-center justify-center gap-1 rounded-sm bg-muted px-1.5 text-xs font-medium whitespace-nowrap text-foreground has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50 has-data-[slot=button]:pe-0 has-data-[slot=combobox-chip-remove]:pe-0';
const removeClasses = '-ms-1 opacity-50 hover:opacity-100';
const iconClasses = 'pointer-events-none';
</script>

<template>
    <ComboboxChipPrimitive :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <slot />
        <ComboboxChipRemovePrimitive v-if="showRemove" :class="removeClasses" :aria-label="t('notifications.remove')">
            <template #render="{ props, children }">
                <Button variant="ghost" size="icon-xs" v-bind="props"><component :is="children" /></Button>
            </template>
            <XIcon :class="iconClasses" aria-hidden="true" />
        </ComboboxChipRemovePrimitive>
    </ComboboxChipPrimitive>
</template>
