import type { Column, ColumnSummaries, IconColumn } from '@halogenhq/core';
import { summarizers, summaryTexts, type SummaryText, CELL } from '@halogenhq/core/table';
import { use, useId, type ComponentProps, type ReactNode } from 'react';
import { IconValue } from '@/components/columns/icon-column';

import { ListCardContext } from '@/components/table/list-frame';
import { Skeleton } from '@/components/ui/skeleton';
import { TableCell, TableFooter, TableHead, TableRow } from '@/components/ui/table';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The props keep the column's alignment and its pinned place.
type SummaryCell = { id: string; props: ComponentProps<'td'> };

// Without `all` while the list's page waits for it, and `null` for a list that sums up its page alone.
export type FooterSummaries = { page?: ColumnSummaries | null; all?: ColumnSummaries | null };

type RowProps = {
    cells: SummaryCell[];
    schemaColumns: Map<string, Column>;
    // What the row sums up: the page's records, all the records, or a group's.
    heading: string;
    values: ColumnSummaries | undefined;
};

// Headed by what it sums up, from the table's first column to the first that summarizes. The cells before the columns,
// such as the selection's, stay empty: a heading in one would widen it on every row.
export function DataTableSummaryRow({ cells, schemaColumns, heading, values }: RowProps) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const summarized = (id: string) => summarizers(schemaColumns.get(id)).length > 0;
    const start = cells.findIndex((cell) => schemaColumns.has(cell.id));
    const first = cells.findIndex((cell) => summarized(cell.id));
    const headingId = useId();
    return (
        <TableRow aria-busy={values ? undefined : true} className="hover:bg-transparent">
            {cells.slice(0, start).map(({ id, props }) => (
                <TableCell key={id} {...props} />
            ))}
            {first > start && (
                <TableHead scope="row" colSpan={first - start} className={cn(CELL, 'text-muted-foreground')}>
                    {heading}
                </TableHead>
            )}
            {cells.slice(first).map(({ id, props }, index) => {
                const column = schemaColumns.get(id);
                const texts = column
                    ? summaryTexts(column, values?.[id], t, { locale, timeZone }).map((text) => ({
                          ...text,
                          shown: summaryValue(column, text),
                      }))
                    : [];
                const content = texts.map((text) => (
                    <div key={text.key} className="whitespace-nowrap">
                        <span className="me-1.5 font-normal text-muted-foreground">{text.label}</span>
                        <span className="tabular-nums">
                            {values ? (
                                text.shown
                            ) : (
                                <Skeleton aria-hidden className="inline-block h-4 w-16 align-middle" />
                            )}
                        </span>
                    </div>
                ));
                // A table whose first column summarizes heads the row in that column's cell.
                return first === start && index === 0 ? (
                    <TableHead
                        key={id}
                        scope="row"
                        aria-labelledby={headingId}
                        {...(props as ComponentProps<'th'>)}
                        className={cn(props.className, 'h-auto py-2')}
                    >
                        <span id={headingId} className="text-muted-foreground">
                            {heading}
                        </span>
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
            {summaries.all !== null && (
                <DataTableSummaryRow {...row} heading={t('table.summary.all', { label })} values={summaries.all} />
            )}
        </TableFooter>
    );
}

type CardsSummaryProps = {
    columns: Column[];
    // What it sums up: the page's records, all the records, or a group's, which a group's heading above its cards
    // already shows.
    heading: string;
    headingShown?: boolean;
    // From edge to edge of the list's card, rather than a box among its boxes.
    isBand?: boolean;
    values: ColumnSummaries | undefined;
};

// Under a list's cards, or a group's, as a table's row of summaries is under its rows. No header names a value's column
// there, so a summary that its kind's word heads takes its column's label too.
export function CardsSummary({ columns, heading, headingShown = true, isBand, values }: CardsSummaryProps) {
    const items = useSummaryItems(columns, values);
    if (items.length === 0) return null;
    return (
        <section
            aria-label={heading}
            aria-busy={values ? undefined : true}
            className={cn(
                'flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm',
                isBand ? 'border-t px-4 py-3' : 'rounded-md border px-3 py-2',
            )}
        >
            {headingShown && (
                <span aria-hidden="true" className="text-muted-foreground">
                    {heading}
                </span>
            )}
            <SummaryItems items={items} loading={!values} />
        </section>
    );
}

// At the end of a group's heading, for a group that is collapsed or sums up a single column.
export function GroupSummary({
    columns,
    values,
    className,
}: {
    columns: Column[];
    values: ColumnSummaries;
    className?: string;
}) {
    return <SummaryItems items={useSummaryItems(columns, values)} className={className} />;
}

type SummaryItem = { key: string; column: string; term: string; value: ReactNode };

function useSummaryItems(columns: Column[], values: ColumnSummaries | undefined): SummaryItem[] {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    return columns.flatMap((column) =>
        summaryTexts(column, values?.[column.name], t, { locale, timeZone }).map((text) => ({
            key: `${column.name}.${text.key}`,
            column: column.name,
            term: text.named ? text.label : t('table.summary.column', { column: column.label, summary: text.label }),
            value: summaryValue(column, text),
        })),
    );
}

function SummaryItems({
    items,
    loading = false,
    className,
}: {
    items: SummaryItem[];
    loading?: boolean;
    className?: string;
}) {
    return (
        <dl className={cn('ms-auto flex min-w-0 flex-wrap items-baseline justify-end gap-x-3 gap-y-0.5', className)}>
            {items.map(({ key, column, term, value }) => (
                <div key={key} className="flex min-w-0 items-baseline gap-1">
                    <dt className="shrink-0 text-muted-foreground">{term}</dt>
                    <dd data-column={column} className={cn('font-medium tabular-nums', loading && 'flex')}>
                        {loading ? <Skeleton aria-hidden className="h-4 w-16" /> : value}
                    </dd>
                </div>
            ))}
        </dl>
    );
}

export function CardsFooterSummary({
    summaries,
    label,
    columns,
}: {
    summaries: FooterSummaries;
    label: string;
    columns: Column[];
}) {
    const t = useTranslator();
    const isBand = use(ListCardContext);
    return (
        <>
            {summaries.page && (
                <CardsSummary
                    columns={columns}
                    heading={t('table.summary.page')}
                    isBand={isBand}
                    values={summaries.page}
                />
            )}
            {summaries.all !== null && (
                <CardsSummary
                    columns={columns}
                    heading={t('table.summary.all', { label })}
                    isBand={isBand}
                    values={summaries.all}
                />
            )}
        </>
    );
}

// A count of an icon column's icons shows each value's icon beside its count, each icon named by its value's label.
function summaryValue(column: Column, { value, icons }: SummaryText): ReactNode {
    if (!icons) return value;
    const format = { ...(column as IconColumn), size: 'sm' as const, iconOnly: true };
    return (
        <span className="inline-flex flex-wrap items-baseline gap-x-3 gap-y-1">
            {icons.map((icon, index) => (
                // The count sets the baseline, which its icon would set at its own foot.
                <span key={index} className="inline-flex items-baseline gap-1">
                    <span className="inline-flex self-center">
                        <IconValue format={format} value={icon.value} />
                    </span>
                    <span>{icon.count}</span>
                </span>
            ))}
        </span>
    );
}
