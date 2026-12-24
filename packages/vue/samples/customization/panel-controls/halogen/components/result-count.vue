<script setup lang="ts">
import { formatNumber } from '@halogenhq/core';
import { useFormattingLocale, useIsBelow, useIsWriting, useTranslator } from '@halogenhq/vue';

defineProps<{ count: number }>();

const t = useTranslator();
const locale = useFormattingLocale();
const isSaving = useIsWriting();
const isPhone = useIsBelow('sm');
</script>

<template>
    <p :aria-busy="isSaving">{{ isPhone ? formatNumber(count, { locale }) : t('controls.results', { count }) }}</p>
</template>
