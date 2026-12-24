<script setup lang="ts">
import type { SavedScreen } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { computed } from 'vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// Another user's screen keeps the words that the model wrote for its owner: its title, its description, its headings,
// its labels and its text. Its figures are resolved for each viewer, and the header says whose its words are.
const { saved } = defineProps<{ description?: string; saved: SavedScreen }>();
const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const writer = computed(() => {
    const date = formatDate(saved.updatedAt, { format: 'date', locale: locale.value, timeZone: timeZone.value });
    return t('screens.written_by', {
        name: saved.owner?.name ?? t('screens.former_user'),
        date: date?.text ?? '',
    });
});
</script>

<template>
    <template v-if="description">{{ description }}</template>
    <span class="block">{{ writer }}</span>
</template>
