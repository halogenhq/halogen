<script setup lang="ts">
import { Radio as RadioPrimitive, RadioIndicator } from '@ui-sdk/vue/radio';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { value, class: className } = defineProps<{ value: string; class?: HTMLAttributes['class'] }>();

const classes =
    'group/radio-group-item peer relative flex aspect-square size-4 shrink-0 rounded-full border border-input outline-none group-has-[:focus-visible]/field-label:ring-0 group-has-[:focus-visible]/field-label:not-data-checked:border-input after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 aria-invalid:aria-checked:border-primary dark:bg-input/30 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground group-has-[:focus-visible]/field-label:data-checked:border-primary dark:data-checked:bg-primary';
const indicator = 'flex size-4 items-center justify-center';
const dot =
    'absolute top-1/2 start-1/2 size-2 -translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 rounded-full bg-primary-foreground';
</script>

<template>
    <RadioPrimitive :value="value" :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default>
            <RadioIndicator :class="indicator">
                <span :class="dot" />
            </RadioIndicator>
        </template>
    </RadioPrimitive>
</template>
