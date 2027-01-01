import { cellState, type Column, type ResourceRecord } from '@halogenhq/core';
import { formatDate, formatDay } from '@halogenhq/core/formatted-date';
import {
    WITHOUT_TEXT,
    cardImage,
    cardPlaces,
    factKind,
    factTip,
    hasSwatch,
    isBlank,
    isPlainDate,
    type PlainColumn,
    type RowState,
    sameRow,
} from '@halogenhq/core/table';
import { memo, use, type ReactNode } from 'react';
import { Tip } from '@/components/patterns/tip';
import { CardBox, cardCell, CardImage, DescriptionCell } from '@/components/table/data-table-cards';
import { RowsContext, SelectRowCheckbox } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

type Props = {
    state: RowState;
    // Of what describes the card, which a screen reader reads after its name.
    factsId: string;
    columns: Column[];
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    // The same functions on each render keep the card as it is.
    menu: (state: RowState) => ReactNode;
    handle: (state: RowState) => ReactNode;
};

// The corner at the end of the facts' line, whose room the line keeps. A mouse finds the checkbox there and drags the
// whole card, the keyboard finds the handle, and a finger has the handle until it selects cards.
const CHECKBOX =
    'absolute end-2.5 bottom-3 flex transition-opacity duration-100 pointer-coarse:hidden pointer-coarse:group-data-selecting/board:flex pointer-fine:opacity-0 pointer-fine:group-hover/card:opacity-100 pointer-fine:focus-within:opacity-100 pointer-fine:group-data-selecting/board:opacity-100';

const HANDLE =
    'absolute end-1.5 bottom-2 z-1 flex rounded-md bg-card-raised pointer-coarse:group-data-selecting/board:hidden pointer-fine:not-focus-within:pointer-events-none pointer-fine:not-focus-within:opacity-0';

// A card as narrow as a board's column: its title with the menu at the end of the first line, then one line for each
// of the description and the facts, 24 px apart.
export const BoardCard = memo(
    function BoardCard({ state, factsId, columns, linkColumn, menu, handle }: Props) {
        const rows = use(RowsContext)!;
        const { record } = state;
        // Over the card's own surface.
        const tint = rows.tint(record, 0, 'pinned');
        const { title, badge, description, meta, under } = cardPlaces(columns, linkColumn, rows.linkColumns, record);
        // As on the cards of a phone, a swatch leads the line under the title.
        const lead = under || description ? meta.find((column) => hasSwatch(column, record)) : undefined;
        const facts = meta.filter((column) => column !== lead);
        const image = cardImage(columns, linkColumn);
        const hooks = rows.hooks(state);
        const kinds = columns
            .filter((column) => (column.card === 'meta' || facts.includes(column)) && column !== lead)
            .map((column) => factKind(column, record));
        const isLabelled = (column: Column) => {
            const kind = factKind(column, record);
            return (
                kind === null ||
                typeof record[column.name] === 'boolean' ||
                kinds.filter((other) => other === kind).length > 1
            );
        };
        return (
            <CardBox
                state={state}
                isCell
                className={cn(
                    'flex-col flex-nowrap items-stretch gap-1 border-transparent bg-card-raised shadow-xs contrast-more:border-border',
                    tint,
                )}
            >
                <div className="flex min-w-0 items-start gap-2">
                    {image && <CardImage column={image} value={record[image.name]} />}
                    {title && (
                        // Over the target of the control under it, and 24 px high where the title takes one line.
                        <div
                            data-column={title.name}
                            className="relative z-1 flex min-w-0 flex-1 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_a]:-my-0.5 [&_a]:py-0.5"
                        >
                            {cardCell(title, record, { withoutDescription: true })}
                        </div>
                    )}
                    <div className="-my-0.5 ms-auto -me-1.5 flex shrink-0">{menu(state)}</div>
                </div>
                <div id={factsId} className="contents">
                    {(under || description) && (
                        <div className="flex min-w-0 items-center gap-2 text-[0.8125rem]/5 text-muted-foreground">
                            {lead && (
                                // Its control's target reaches past the line, which stays as high as its text.
                                <div
                                    data-column={lead.name}
                                    className="-my-3 flex max-w-1/2 min-w-0 shrink-0 text-foreground has-[button]:-me-2"
                                >
                                    <span className="sr-only">{lead.label}: </span>
                                    {cardCell(lead, record, { truncate: true })}
                                </div>
                            )}
                            {title && under && (
                                <span data-column={title.name} data-cell-description="" className="truncate">
                                    {under}
                                </span>
                            )}
                            {description && !under && <DescriptionCell column={description} record={record} />}
                        </div>
                    )}
                    {description && under && (
                        <div className="flex min-w-0 text-muted-foreground">
                            <DescriptionCell column={description} record={record} />
                        </div>
                    )}
                    <div className="mt-0.5 flex min-h-6 min-w-0 pointer-coarse:pe-6">
                        {(badge || facts.length > 0) && (
                            <dl className="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3 gap-y-1 text-[0.8125rem]/5 [&_a]:-my-1 [&_a]:min-h-6">
                                {[...(badge ? [badge] : []), ...facts].map((column) => (
                                    <Fact
                                        key={column.name}
                                        column={column}
                                        record={record}
                                        labelled={column !== badge && isLabelled(column)}
                                    />
                                ))}
                            </dl>
                        )}
                    </div>
                </div>
                {(state.expands || hooks) && (
                    <div className="flex items-center justify-end gap-1">
                        {hooks}
                        {rows.expandToggle(state, true)}
                    </div>
                )}
                {rows.expansion(state)}
                <div className={CHECKBOX}>
                    <SelectRowCheckbox />
                </div>
                <div className={cn(HANDLE, tint, 'empty:hidden')}>{handle(state)}</div>
            </CardBox>
        );
    },
    (previous, next) =>
        previous.columns === next.columns &&
        previous.linkColumn === next.linkColumn &&
        previous.menu === next.menu &&
        previous.handle === next.handle &&
        sameRow(previous.state, next.state),
);

function Fact({ column, record, labelled }: { column: Column; record: ResourceRecord; labelled: boolean }) {
    const own = cellState(record, column.name);
    const value = record[column.name];
    const day = !isBlank(value) && isPlainDate(column) && !own?.url && typeof value === 'string' && (
        <Day column={column} value={value} labelled={labelled} />
    );
    const shown = day || cardCell(column, record, { truncate: true });
    const tip = !labelled && !day && !own?.peek && !own?.tooltip && factTip(column, value);
    return (
        <div
            className={cn(
                'flex max-w-full min-w-0 gap-1',
                // A day of the panel's own format is short, so the days of a column line up at its end, where one moves for the
                // checkbox, into the room before it.
                day &&
                    !labelled &&
                    'ms-auto ps-4 text-muted-foreground transition-transform duration-100 pointer-fine:group-focus-within/card:-translate-x-6 pointer-fine:group-hover/card:-translate-x-6 pointer-fine:group-data-selecting/board:-translate-x-6 pointer-fine:group-focus-within/card:rtl:translate-x-6 pointer-fine:group-hover/card:rtl:translate-x-6 pointer-fine:group-data-selecting/board:rtl:translate-x-6',
                WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
            )}
        >
            <dt className={labelled ? 'shrink-0 text-muted-foreground' : 'sr-only'}>{column.label}</dt>
            <dd data-column={column.name} className="flex min-w-0">
                {tip ? (
                    <Tip type="label" text={tip} render={<span className="flex min-w-0" />}>
                        {shown}
                    </Tip>
                ) : (
                    shown
                )}
            </dd>
        </div>
    );
}

function Day({ column, value, labelled }: { column: PlainColumn; value: string; labelled: boolean }) {
    const locale = useFormattingLocale();
    const panelZone = useTimeZone();
    const zone = { locale, timeZone: column.timezone ?? panelZone };
    const day = formatDay(value, zone);
    if (!day) return cardCell(column, { [column.name]: value }, { truncate: true });
    const more = column.dateTooltip && formatDate(value, { ...zone, format: column.dateTooltip })?.text;
    const full = more && more !== day.full ? `${day.full} · ${more}` : day.full;
    return (
        <Tip
            type="label"
            text={labelled ? full : `${column.label}: ${full}`}
            render={<span className="cursor-default" />}
        >
            <time suppressHydrationWarning dateTime={day.machine}>
                {/* A finger opens no tooltip, so a screen reader reads the whole date. */}
                <span aria-hidden="true">{day.text}</span>
                <span className="sr-only">{day.full}</span>
            </time>
        </Tip>
    );
}
