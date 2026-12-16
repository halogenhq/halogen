import type { Column, ColumnSummaries } from '@halogenhq/core';
import { summarizers, summaryTexts } from '@halogenhq/core/table';
import type { ComponentProps } from 'react';
import { Skeleton } from '@/components/ui/skeleton';
import { TableCell, TableFooter, TableHead, TableRow } from '@/components/ui/table';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The props keep the column's alignment and its pinned place.
type SummaryCell = { id: string; props: ComponentProps<'td'> };

// Without `all` while the list's page waits for it.
export type FooterSummaries = { page?: ColumnSummaries | null; all?: ColumnSummaries };

type RowProps = {
    cells: SummaryCell[];
    schemaColumns: Map<string, Column>;
    // What the row sums up: the page's records, all the records, or a group's.
    heading: string;
    values: ColumnSummaries | undefined;
};

// Headed by what it sums up across the columns before the first that summarizes.
export function DataTableSummaryRow({ cells, schemaColumns, heading, values }: RowProps) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const summarized = (id: string) => summarizers(schemaColumns.get(id)).length > 0;
    const span = Math.max(
        cells.findIndex((cell) => summarized(cell.id)),
        0,
    );
    return (
        <TableRow aria-busy={values ? undefined : true} className="hover:bg-transparent">
            {span > 0 && (
                <TableHead scope="row" colSpan={span} className="text-muted-foreground">
                    {heading}
                </TableHead>
            )}
            {cells.slice(span).map(({ id, props }, index) => {
                const column = schemaColumns.get(id);
                const texts = column ? summaryTexts(column, values?.[id], t, { locale, timeZone }) : [];
                const content = texts.map(({ kind, label, value }) => (
                    <div key={kind} className="flex flex-col">
                        <span className="text-xs font-normal text-muted-foreground">{label}</span>
                        <span className="tabular-nums">
                            {values ? (
                                value
                            ) : (
                                <Skeleton
                                    aria-hidden
                                    className="inline-block h-4 w-16 align-middle motion-reduce:animate-none"
                                />
                            )}
                        </span>
                    </div>
                ));
                // A table whose first column summarizes heads the row in that column's cell.
                return span === 0 && index === 0 ? (
                    <TableHead key={id} scope="row" {...(props as ComponentProps<'th'>)}>
                        <span className="text-muted-foreground">{heading}</span>
                        {content}
                    </TableHead>
                ) : (
                    <TableCell key={id} {...props}>
                        {content}
                    </TableCell>
                );
            })}
        </TableRow>
    );
}

export function DataTableSummary({
    summaries,
    label,
    ...row
}: Omit<RowProps, 'heading' | 'values'> & { summaries: FooterSummaries; label: string }) {
    const t = useTranslator();
    return (
        <TableFooter className="bg-card">
            {summaries.page && (
                <DataTableSummaryRow {...row} heading={t('table.summary.page')} values={summaries.page} />
            )}
            <DataTableSummaryRow {...row} heading={t('table.summary.all', { label })} values={summaries.all} />
        </TableFooter>
    );
}
