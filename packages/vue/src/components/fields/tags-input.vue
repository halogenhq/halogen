<script setup lang="ts">
import { colorClass, errorId, isBlankText, trim, type SplitKey, type TagsInput } from '@halogenhq/core';
import type { ComboboxQueryChangeReason } from '@ui-sdk/vue/combobox';
import { computed, ref } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import ValueChips, { CHIPS_BOX } from '@/components/fields/value-chips.vue';
import {
    Combobox,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxItem,
    ComboboxList,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { component, value, disabled } = defineProps<ControlProps<TagsInput>>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();
const announcement = useListAnnouncement();
const anchor = useComboboxAnchor();

// The list closes as the person moves on from the input, which keeps the text they typed.
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

const tags = computed(() => (Array.isArray(value) ? value.map(String) : []));
const query = ref('');
const editable = computed(() => !disabled && !component.readOnly);

// Splits `typed` at the separator, and keeps `rest` in the input.
function add(typed: string, rest = '') {
    const { separator, maxItems } = component;
    const added = (separator ? typed.split(separator) : [typed])
        .map(trim)
        .filter((tag, index, all) => tag !== '' && !tags.value.includes(tag) && all.indexOf(tag) === index)
        .slice(0, maxItems == null ? undefined : Math.max(0, maxItems - tags.value.length));
    query.value = rest;
    if (added.length > 0) emit('change', [...tags.value, ...added]);
}

function split(event: KeyboardEvent) {
    if (!editable.value || event.isComposing || !component.splitKeys?.includes(event.key as SplitKey)) return;
    if (event.key === 'Tab' && isBlankText(query.value)) return;
    event.preventDefault();
    add(query.value);
}

function onQueryChange(typed: string, details: { reason: ComboboxQueryChangeReason; composing?: boolean }) {
    if (LEAVING.has(details.reason)) return add(query.value);
    const { separator } = component;
    const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
    if (!separator || end < 0) return (query.value = typed);
    add(typed.slice(0, end), typed.slice(end + separator.length));
}

function onValueChange(next: string[]) {
    if (component.maxItems == null || next.length <= component.maxItems) emit('change', next);
}
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <Combobox
            multiple
            allow-custom-value
            :announcement="announcement"
            :name="component.name"
            :value="tags"
            :query="query"
            :disabled="disabled"
            :read-only="component.readOnly ?? undefined"
            @value-change="onValueChange"
            @query-change="onQueryChange"
        >
            <ComboboxChips ref="anchor" :class="cn(CHIPS_BOX, disabled && 'opacity-50')">
                <ValueChips
                    v-slot="{ value: tag }"
                    :name-of="(tag) => tag"
                    :remove-label="editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined"
                    :reorderable="editable && !!component.reorderable"
                    :buttons="!!component.reorderableWithButtons"
                    :class="component.color ? colorClass(component.color, 'subtle') : undefined"
                    @reorder="(keys) => emit('change', keys)"
                    >{{ component.tagPrefix }}{{ tag }}{{ component.tagSuffix }}</ValueChips
                >
                <ComboboxChipsInput
                    :id="id"
                    :placeholder="editable ? (component.placeholder ?? t('forms.fields.tags.placeholder')) : undefined"
                    enterkeyhint="enter"
                    :aria-invalid="!!error"
                    :aria-describedby="ariaDescribedBy"
                    class="placeholder:text-muted-foreground max-md:text-base"
                    @keydown="split"
                    @blur="emit('blur')"
                />
            </ComboboxChips>
            <ComboboxContent :anchor="anchor">
                <ComboboxList>
                    <ComboboxItem v-for="suggestion in component.suggestions" :key="suggestion" :value="suggestion">
                        {{ suggestion }}
                    </ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
