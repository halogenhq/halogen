<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { useIsOnCard } from '@/components/table/list-frame';
import { useTranslator } from '@/lib/i18n';
import CardsSummary from './cards-summary.vue';
import type { FooterSummaries } from './summaries';

defineProps<{ summaries: FooterSummaries; label: string; columns: Column[] }>();
const t = useTranslator();
const isBand = useIsOnCard();
</script>

<template>
    <CardsSummary
        v-if="summaries.page"
        :columns="columns"
        :heading="t('table.summary.page')"
        :is-band="isBand"
        :values="summaries.page"
    />
    <CardsSummary
        v-if="summaries.all !== null"
        :columns="columns"
        :heading="t('table.summary.all', { label })"
        :is-band="isBand"
        :values="summaries.all"
    />
</template>
