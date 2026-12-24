<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import { useTranslator } from '@/lib/i18n';
    import CardsSummary from './cards-summary.svelte';
    import type { FooterSummaries } from './summaries';

    let { summaries, label, columns }: { summaries: FooterSummaries; label: string; columns: Column[] } = $props();
    const t = useTranslator();
</script>

{#if summaries.page}
    <CardsSummary {columns} heading={t('table.summary.page')} values={summaries.page} />
{/if}
{#if summaries.all !== null}
    <CardsSummary {columns} heading={t('table.summary.all', { label })} values={summaries.all} />
{/if}
