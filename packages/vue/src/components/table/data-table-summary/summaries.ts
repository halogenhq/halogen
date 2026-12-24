import type { Column, ColumnSummaries } from '@halogenhq/core';
import { summaryTexts, type SummaryText } from '@halogenhq/core/table';
import type { StyleValue } from 'vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The props keep the column's alignment and its pinned place.
export type SummaryCell = { id: string; props: { class: string; style: StyleValue } & Record<string, unknown> };

// Without `all` while the list's page waits for it, and `null` for a list that sums up its page alone.
export type FooterSummaries = { page?: ColumnSummaries | null; all?: ColumnSummaries | null };

// What a column's values sum up to, in the user's formats.
export function useSummaryTexts(): (column: Column, values: ColumnSummaries | undefined) => SummaryText[] {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return (column, values) =>
        summaryTexts(column, values?.[column.name], t, { locale: locale.value, timeZone: timeZone.value });
}
