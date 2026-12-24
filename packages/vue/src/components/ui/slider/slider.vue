<script setup lang="ts">
import { Slider as SliderRoot, SliderControl, SliderIndicator, SliderThumb, SliderTrack } from '@ui-sdk/vue/slider';
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    modelValue = undefined,
    defaultValue = undefined,
    min = 0,
    max = 100,
    class: className,
} = defineProps<{
    modelValue?: number | number[];
    defaultValue?: number | number[];
    min?: number;
    max?: number;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ 'update:modelValue': [value: number | number[]] }>();

const values = computed(() => [modelValue, defaultValue].find((value) => Array.isArray(value)) ?? [min, max]);

const classes = {
    control:
        'relative flex w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:min-h-40 data-vertical:w-auto data-vertical:flex-col',
    track: 'relative grow overflow-hidden rounded-full bg-muted select-none data-horizontal:h-1 data-horizontal:w-full data-vertical:h-full data-vertical:w-1',
    indicator: 'bg-primary select-none data-horizontal:h-full data-vertical:w-full',
    thumb: 'relative block size-3 shrink-0 rounded-full border border-ring bg-white ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 disabled:pointer-events-none disabled:opacity-50',
};
</script>

<template>
    <SliderRoot
        :class="cn('data-horizontal:w-full data-vertical:h-full', className)"
        :default-value="defaultValue"
        :model-value="modelValue"
        :min="min"
        :max="max"
        thumb-alignment="edge"
        @update:model-value="emit('update:modelValue', $event)"
    >
        <SliderControl :class="classes.control">
            <SliderTrack :class="classes.track">
                <SliderIndicator :class="classes.indicator" />
            </SliderTrack>
            <SliderThumb v-for="(_, index) in values" :key="index" :index="index" :class="classes.thumb" />
        </SliderControl>
    </SliderRoot>
</template>
