<script setup lang="ts">
import type { PresentedField } from '@halogenhq/core';
import { computed } from 'vue';
import { isBlank } from '@/components/columns/placeholder';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { cn } from '@/lib/cn';

// Keeps the text box's role, which names it by its label and says that it is read-only, and takes the focus as a
// read-only input does.
const { component, value } = defineProps<{
    component: Extract<PresentedField, { component: 'TextInput' | 'Textarea' }>;
    value: unknown;
}>();

const labelId = computed(() => `${component.name}-label`);
const blank = computed(() => isBlank(value));

// A unit in words stands apart from its number, as in "14 min", and a symbol doesn't, as in "14%".
const spaced = (suffix: string) => (/^\p{L}/u.test(suffix) ? `\u00a0${suffix}` : suffix);

const text = computed(() => {
    if (blank.value) return '—';
    if (component.component !== 'TextInput') return String(value);
    return `${component.prefix ?? ''}${String(value)}${component.suffix ? spaced(component.suffix) : ''}`;
});
</script>

<template>
    <div :class="cn('flex min-w-0', component.inlineLabel ? 'flex-row items-start gap-4' : 'flex-col gap-2')">
        <span
            :id="labelId"
            :class="
                cn(
                    ENTRY_LABEL,
                    component.hiddenLabel && 'sr-only',
                    component.inlineLabel && 'w-32 shrink-0 pt-0.5 sm:w-40',
                )
            "
            >{{ component.label }}</span
        >
        <div
            role="textbox"
            tabindex="0"
            aria-readonly="true"
            :aria-labelledby="labelId"
            :aria-multiline="component.component === 'Textarea' || undefined"
            :class="
                cn(
                    'min-w-0 rounded-sm text-sm break-words whitespace-pre-line',
                    blank ? 'text-muted-foreground' : 'text-foreground',
                )
            "
        >
            {{ text }}
        </div>
    </div>
</template>
