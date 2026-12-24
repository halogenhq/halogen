<script setup lang="ts">
import type { DateTimePicker } from '@halogenhq/core';
import { partsOf, zoneNote } from '@halogenhq/core/date-time';
import { computed } from 'vue';
import { Tip } from '@/components/patterns/tip';
import { FieldTitle } from '@/components/ui/field';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePickerZone } from './parts';

// The zone of `inputs`. Where their dates have different offsets in it, as across a clock change, each names its own.
const { inputs, values } = defineProps<{ id: string; inputs: DateTimePicker[]; values: unknown[] }>();
const t = useTranslator();
const zone = usePickerZone(() => inputs[0]);
const locale = useFormattingLocale();
const lines = computed(() => {
    const offsets = inputs.map((input, index) => {
        const value = values[index];
        const parts = partsOf(typeof value === 'string' ? value : '', input, zone.value);
        return zoneNote(input, parts, zone.value, locale.value)?.offset ?? zone.value;
    });
    return new Set(offsets).size === 1
        ? offsets.slice(0, 1)
        : offsets.map((offset, index) => `${inputs[index].label}: ${offset}`);
});
</script>

<template>
    <div data-halogen-time-zone="" class="flex flex-col gap-2">
        <FieldTitle class="min-h-5">{{ t('forms.fields.date.time_zone') }}</FieldTitle>
        <Tip
            type="label"
            :text="zone"
            class="flex min-h-8 flex-col justify-center text-sm text-muted-foreground tabular-nums"
        >
            <template #render="{ props, children }">
                <span v-bind="props" :id="id"><component :is="children" /></span>
            </template>
            <span v-for="line in lines" :key="line">{{ line }}</span>
        </Tip>
    </div>
</template>
