import type { Column, ColumnSummaries, TableSummaries } from '@halogenhq/core';
import { summarizers, summaryTexts } from '@halogenhq/core/table';
import type { ComponentProps } from 'react';
import { TableCell, TableFooter, TableHead, TableRow } from '@/components/ui/table';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/** A shown column of the table, by id, with the props of its cells, which keep its alignment and its pinned place. */
type SummaryCell = { id: string; props: ComponentProps<'td'> };

type RowProps = {
    /** The table's shown columns, in order. */
    cells: SummaryCell[];
    schemaColumns: Map<string, Column>;
    /** What the row sums up: the page's records, all the records, or a group's. */
    heading: string;
    values: ColumnSummaries;
};

/**
 * A row of summaries under the columns that summarize their values, headed by what it sums up across the columns
 * before the first of them.
 */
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
        <TableRow data-halogen-table-summary="" className="hover:bg-transparent">
            {span > 0 && (
                <TableHead scope="row" colSpan={span} className="text-muted-foreground">
                    {heading}
                </TableHead>
            )}
            {cells.slice(span).map(({ id, props }, index) => {
                const column = schemaColumns.get(id);
                const texts = column ? summaryTexts(column, values[id], t, { locale, timeZone }) : [];
                const content = texts.map(({ kind, label, value }) => (
                    <div key={kind} className="flex flex-col">
                        <span className="text-xs font-normal text-muted-foreground">{label}</span>
                        <span className="tabular-nums">{value}</span>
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

/**
 * The table's footer of summaries: the page's records', when the list has other pages, then all the records' that
 * its search, filters and tab keep.
 */
export function DataTableSummary({
    summaries,
    label,
    ...row
}: Omit<RowProps, 'heading' | 'values'> & { summaries: TableSummaries; label: string }) {
    const t = useTranslator();
    return (
        <TableFooter className="bg-muted">
            {summaries.page && (
                <DataTableSummaryRow {...row} heading={t('table.summary.page')} values={summaries.page} />
            )}
            <DataTableSummaryRow {...row} heading={t('table.summary.all', { label })} values={summaries.all} />
        </TableFooter>
    );
}
