<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { ComboboxTrigger as ComboboxTriggerPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = "[&_svg:not([class*='size-'])]:size-4";
const iconClasses = 'pointer-events-none size-4 text-muted-foreground';
</script>

<template>
    <ComboboxTriggerPrimitive :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <slot />
        <ChevronDownIcon :class="iconClasses" aria-hidden="true" />
    </ComboboxTriggerPrimitive>
</template>
