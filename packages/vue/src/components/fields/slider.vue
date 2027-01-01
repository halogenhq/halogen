<script setup lang="ts">
import { errorId, type Slider } from '@halogenhq/core';
import {
    Slider as SliderRoot,
    SliderControl,
    SliderIndicator,
    SliderThumb,
    SliderTrack,
    SliderValue,
} from '@ui-sdk/vue/slider';
import { computed } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Field, FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// A nullable column's empty value shows the thumbs at the ends until one moves. It composes UI SDK's slider parts in the
// registry slider's look, since each thumb's range input needs a name of its own and the label sits above the track.
const { component, value } = defineProps<ControlProps<Slider>>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

const shown = computed(() => {
    const { minValue, maxValue, range } = component;
    if (range) return Array.isArray(value) && value.length === 2 ? value.map(Number) : [minValue, maxValue];
    return typeof value === 'number' ? value : minValue;
});
const thumbs = computed(() => {
    const { label, range } = component;
    return range ? [t('forms.fields.slider.low', { label }), t('forms.fields.slider.high', { label })] : [label];
});
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <SliderRoot
            :id="id"
            :value="shown"
            :min="component.minValue"
            :max="component.maxValue"
            :step="component.step ?? undefined"
            :required="component.required"
            :disabled="disabled"
            :read-only="component.readOnly ?? undefined"
            thumb-alignment="edge"
            class="flex w-full flex-col gap-3"
            @value-change="(next) => emit('change', next)"
            @value-commit="emit('blur')"
        >
            <div class="flex items-center justify-between gap-2">
                <FieldHeading :id="id" :component="component" />
                <SliderValue class="text-sm text-muted-foreground tabular-nums" />
            </div>
            <SliderControl
                class="relative flex w-full touch-none items-center py-2 select-none data-disabled:opacity-50"
            >
                <SliderTrack class="relative h-1 w-full grow overflow-hidden rounded-full bg-muted select-none">
                    <SliderIndicator class="h-full bg-primary select-none" />
                </SliderTrack>
                <SliderThumb
                    v-for="(name, index) in thumbs"
                    :key="index"
                    :index="index"
                    :aria-label="name"
                    :aria-describedby="ariaDescribedBy"
                    :data-invalid="error ? '' : undefined"
                    class="relative block size-3 shrink-0 rounded-full border border-ring bg-white ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 data-disabled:pointer-events-none data-invalid:border-destructive data-invalid:focus-visible:ring-ring pointer-coarse:after:-inset-4"
                />
            </SliderControl>
        </SliderRoot>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
