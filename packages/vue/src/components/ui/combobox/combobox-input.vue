<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import {
    ComboboxInput as ComboboxInputPrimitive,
    ComboboxTrigger as ComboboxTriggerPrimitive,
} from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import ComboboxClear from './combobox-clear.vue';

defineOptions({ inheritAttrs: false });

const {
    disabled = false,
    showTrigger = true,
    showClear = false,
    class: className,
} = defineProps<{
    disabled?: boolean;
    showTrigger?: boolean;
    showClear?: boolean;
    class?: HTMLAttributes['class'];
}>();

const classes = 'w-auto';
const inputClasses =
    'h-8 w-full min-w-0 flex-1 rounded-none border-0 border-input bg-transparent px-2.5 py-1 text-base shadow-none ring-0 transition-colors outline-none file:h-6 file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-0 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-transparent disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-0 aria-invalid:ring-destructive/20 md:text-sm dark:bg-transparent dark:disabled:bg-transparent dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40';
const triggerClasses =
    "group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent [&_svg:not([class*='size-'])]:size-4";
const iconClasses = 'pointer-events-none size-4 text-muted-foreground';
</script>

<template>
    <InputGroup :class="cn(classes, className)">
        <ComboboxInputPrimitive :disabled="disabled" v-bind="$attrs">
            <template #render="scope">
                <slot v-if="$slots.render" name="render" v-bind="scope" />
                <input v-else v-bind="scope.props" data-slot="input-group-control" :class="inputClasses" />
            </template>
        </ComboboxInputPrimitive>
        <InputGroupAddon align="inline-end">
            <ComboboxTriggerPrimitive v-if="showTrigger" :class="triggerClasses" :disabled="disabled">
                <template #render="{ props, children }">
                    <InputGroupButton size="icon-xs" variant="ghost" v-bind="props">
                        <component :is="children" />
                    </InputGroupButton>
                </template>
                <ChevronDownIcon :class="iconClasses" aria-hidden="true" />
            </ComboboxTriggerPrimitive>
            <ComboboxClear v-if="showClear" :disabled="disabled" />
        </InputGroupAddon>
        <slot />
    </InputGroup>
</template>
