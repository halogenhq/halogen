<script lang="ts">
import type { ColorFormat } from '@halogenhq/core';

// As the server's rule for a hex color checks it.
const HEX = '#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})';

// The space whose channels the picker edits for each format, which writes the value in that format.
const SPACES = { hex: 'hsv', rgb: 'srgb', hsl: 'hsl', oklch: 'oklch' } as const satisfies Record<ColorFormat, string>;

// The color that the picker's parts start from while the input holds none.
const START = { hex: '#808080', rgb: 'rgb(128 128 128)', hsl: 'hsl(0 0% 50%)', oklch: 'oklch(0.6 0 0)' };

const THUMB = 'size-4 rounded-full border-2 border-white bg-(--color-picker-color) shadow-sm';
</script>

<script setup lang="ts">
import { errorId, type ColorPicker } from '@halogenhq/core';
import { SlashIcon, XIcon } from '@lucide/vue';
import { parseColor } from '@ui-sdk/vue/color';
import {
    ColorPickerArea,
    ColorPickerAreaCanvas,
    ColorPickerAreaThumb,
    ColorPicker as ColorPickerRoot,
    ColorPickerSlider,
    ColorPickerSliderThumb,
    ColorPickerSwatch,
    ColorPickerSwatches,
    ColorPickerSwatchItem,
} from '@ui-sdk/vue/color-picker';
import { computed, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// The input is the field's own, beside UI SDK's color picker, so that it may stay empty.
const { component, value } = defineProps<ControlProps<ColorPicker>>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

const format = computed(() => component.format ?? 'hex');
const text = computed(() => (typeof value === 'string' ? value : ''));
const color = computed(() => (parseColor(text.value) ? text.value : null));
const write = (next: string) => emit('change', component.nullable && next === '' ? null : next);
// The picker opens under the whole field, not under the swatch inside it.
const group = useTemplateRef<ComponentPublicInstance>('group');
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <InputGroup ref="group" :aria-disabled="disabled || undefined">
            <InputGroupAddon align="inline-start">
                <ColorPickerRoot
                    :value="color ?? START[format]"
                    :space="SPACES[format]"
                    :disabled="disabled"
                    :read-only="component.readOnly ?? undefined"
                    :aria-label="component.label"
                    @value-change="(next: string) => write(next)"
                >
                    <Popover>
                        <!-- 24px, the smallest target WCAG 2.2 allows (2.5.8). -->
                        <PopoverTrigger
                            :aria-label="t('forms.fields.color.pick')"
                            :aria-controls="id"
                            :disabled="disabled"
                            class="relative size-6 shrink-0 cursor-pointer overflow-hidden rounded-sm border border-border disabled:cursor-not-allowed"
                        >
                            <ColorPickerSwatch v-if="color" class="absolute inset-0 bg-(--color-picker-color)" />
                            <span
                                v-else
                                aria-hidden="true"
                                :title="t('forms.fields.color.empty')"
                                class="absolute inset-0"
                            >
                                <SlashIcon class="size-full text-destructive" />
                            </span>
                        </PopoverTrigger>
                        <PopoverContent :anchor="elementOf(group) ?? undefined" align="start" class="w-64">
                            <ColorPickerArea
                                :aria-label="t('forms.fields.color.area', { label: component.label })"
                                class="relative h-36 w-full rounded-md bg-(image:--color-area-background)"
                            >
                                <ColorPickerAreaCanvas v-if="format === 'oklch'" class="absolute inset-0" />
                                <ColorPickerAreaThumb :class="THUMB" />
                            </ColorPickerArea>
                            <ColorPickerSlider
                                channel="hue"
                                :aria-label="t('forms.fields.color.hue')"
                                class="relative h-3 w-full rounded-full bg-(image:--color-slider-background)"
                            >
                                <ColorPickerSliderThumb :class="THUMB" />
                            </ColorPickerSlider>
                            <ColorPickerSlider
                                v-if="component.alpha"
                                channel="alpha"
                                :aria-label="t('forms.fields.color.alpha')"
                                class="relative h-3 w-full rounded-full alpha-track"
                            >
                                <ColorPickerSliderThumb :class="THUMB" />
                            </ColorPickerSlider>
                            <ColorPickerSwatches
                                v-if="component.swatches?.length"
                                :aria-label="t('forms.fields.color.swatches')"
                                class="flex flex-wrap gap-1.5"
                            >
                                <ColorPickerSwatchItem
                                    v-for="swatch in component.swatches"
                                    :key="swatch"
                                    :value="swatch"
                                    class="size-6 cursor-pointer rounded-sm border border-border bg-(--color-picker-color) data-[selected]:ring-2 data-[selected]:ring-ring"
                                />
                            </ColorPickerSwatches>
                        </PopoverContent>
                    </Popover>
                </ColorPickerRoot>
            </InputGroupAddon>
            <InputGroupInput
                :id="id"
                :name="component.name"
                :value="text"
                :required="component.required"
                :disabled="disabled"
                :read-only="component.readOnly ?? undefined"
                :placeholder="component.placeholder ?? START[format]"
                :pattern="format === 'hex' ? HEX : undefined"
                spellcheck="false"
                autocomplete="off"
                class="font-mono"
                :aria-invalid="!!error"
                :aria-describedby="ariaDescribedBy"
                @value-change="write"
                @blur="emit('blur')"
            />
            <InputGroupAddon v-if="component.nullable && text !== '' && !component.readOnly" align="inline-end">
                <InputGroupButton
                    size="icon-xs"
                    :aria-label="t('forms.fields.color.clear')"
                    :aria-controls="id"
                    :disabled="disabled"
                    @click="write('')"
                >
                    <XIcon />
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
