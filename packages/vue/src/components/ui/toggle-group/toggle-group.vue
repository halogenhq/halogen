<script setup lang="ts">
import { ToggleGroup as ToggleGroupPrimitive } from '@ui-sdk/vue/toggle';
import { provide, reactive, toRef, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { toggleGroupKey, type ToggleGroupContext } from './context';

const {
    variant,
    size,
    spacing = 2,
    orientation = 'horizontal',
    class: className,
} = defineProps<{
    variant?: ToggleGroupContext['variant'];
    size?: ToggleGroupContext['size'];
    spacing?: number;
    orientation?: 'horizontal' | 'vertical';
    class?: HTMLAttributes['class'];
}>();

provide(
    toggleGroupKey,
    reactive({
        variant: toRef(() => variant),
        size: toRef(() => size),
        spacing: toRef(() => spacing),
        orientation: toRef(() => orientation),
    }),
);

const classes =
    'group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] rounded-lg data-[size=sm]:rounded-[min(var(--radius-md),10px)] data-vertical:flex-col data-vertical:items-stretch';
</script>

<template>
    <ToggleGroupPrimitive
        :data-variant="variant"
        :data-size="size"
        :data-spacing="spacing"
        :orientation="orientation"
        :style="{ '--gap': spacing }"
        :class="cn(classes, className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ToggleGroupPrimitive>
</template>
