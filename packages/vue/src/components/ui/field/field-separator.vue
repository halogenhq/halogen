<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'relative -my-2 h-5 text-sm group-data-[variant=outline]/field-group:-mb-2';
const separatorClasses = 'absolute inset-0 top-1/2';
const contentClasses = 'relative mx-auto block w-fit bg-background px-2 text-muted-foreground';
</script>

<template>
    <div data-slot="field-separator" :data-content="!!$slots.default" :class="cn(classes, className)">
        <Separator :class="separatorClasses" />
        <span v-if="$slots.default" :class="contentClasses" data-slot="field-separator-content">
            <slot />
        </span>
    </div>
</template>
