<script lang="ts">
import type { TextFormat } from '@halogenhq/core/value-look';
import { lazyPart } from '@/lib/lazy';

const PhoneNumber = lazyPart(() => import('@/components/phone-number.vue'));
</script>

<script setup lang="ts">
import { formatNumber } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { forValue, valueText } from '@halogenhq/core/table';
import { computed } from 'vue';
import Cut from './cut.vue';
import { useRecords } from './text';
import PartSuspense from '@/components/suspense.vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useLanguage, useTranslator } from '@/lib/i18n';
import { codeName } from '@halogenhq/core/codes';

// A value in its column's or its entry's format, without its color, its prefix and its suffix.
const { format, item } = defineProps<{ format: TextFormat; item: unknown }>();

const t = useTranslator();
const timeZone = useTimeZone();
const locale = useFormattingLocale();
const language = useLanguage();
const records = useRecords();

const label = computed(() => forValue(format.labels, item)?.label);

const written = computed(() => {
    if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
    return (format.numeric && formatNumber(item, { locale: locale.value, ...format.numeric })) || undefined;
});

const date = computed(() => {
    if (!format.format || typeof item !== 'string') return null;
    if (format.format === 'since') records();
    return formatDate(item, {
        format: format.format,
        locale: locale.value,
        timeZone: format.timezone ?? timeZone.value,
        dateStyle: format.dateStyle ?? undefined,
        timeStyle: format.timeStyle ?? undefined,
    });
});
</script>

<template>
    <Cut v-if="label !== undefined" :text="label" :words="format.words" :limit="format.limit" />
    <!-- The server that renders the page may name the code otherwise than the browser. -->
    <span v-else-if="format.nameOf && typeof item === 'string'" data-allow-mismatch="children">
        <Cut
            :text="codeName(format.nameOf, item, language, format.codes)"
            :words="format.words"
            :limit="format.limit"
        />
    </span>
    <PartSuspense v-else-if="format.phone && typeof item === 'string'">
        <PhoneNumber :value="item" :format="format.phone" :linked="!!format.linked" />
        <template #fallback>{{ item }}</template>
    </PartSuspense>
    <template v-else-if="written !== undefined">{{ written }}</template>
    <time
        v-else-if="date"
        data-allow-mismatch=""
        :datetime="date.machine"
        :title="format.format === 'dateTime' ? undefined : date.full"
        >{{ date.text }}</time
    >
    <Cut v-else :text="valueText(item)" :words="format.words" :limit="format.limit" />
</template>
