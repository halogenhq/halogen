import type { Alignment, Column, ColumnLayout, ContainerSize, ResourceRecord, ResponsiveCount } from '@halogenhq/core';
import { imageAlt, imagesOf, openLabel } from '@halogenhq/core/files';
import { gridColumns } from '@halogenhq/core/grid';
import {
    WITHOUT_TEXT,
    actsOnTitleLine,
    cardImage,
    cardPlaces,
    firstColumn,
    hasSwatch,
    isControlColumn,
    isDateColumn,
    showsMark,
    type ImageColumn,
} from '@halogenhq/core/table';
import { ChevronDownIcon } from 'lucide-react';
import { memo, use, useState, type MouseEvent as ReactMouseEvent, type ReactNode } from 'react';
import {
    DataCell,
    RowContext,
    RowsContext,
    sameRow,
    SelectRowCheckbox,
    type RowState,
} from '@/components/table/data-table-cells';
import { OPENS_IMAGE } from '@/components/columns/image-column';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { GridLayout } from '@/components/fields/grid';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Item, ItemContent, ItemMedia } from '@/components/ui/item';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const SPLIT_FROM: Record<ContainerSize, string> = {
    xs: 'flex-col @xs:flex-row @xs:items-center',
    sm: 'flex-col @sm:flex-row @sm:items-center',
    md: 'flex-col @md:flex-row @md:items-center',
    lg: 'flex-col @lg:flex-row @lg:items-center',
    xl: 'flex-col @xl:flex-row @xl:items-center',
    '2xl': 'flex-col @2xl:flex-row @2xl:items-center',
    '3xl': 'flex-col @3xl:flex-row @3xl:items-center',
    '4xl': 'flex-col @4xl:flex-row @4xl:items-center',
    '5xl': 'flex-col @5xl:flex-row @5xl:items-center',
    '6xl': 'flex-col @6xl:flex-row @6xl:items-center',
    '7xl': 'flex-col @7xl:flex-row @7xl:items-center',
};

const STACK_ALIGNMENTS: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

const ONE_COLUMN: ResponsiveCount = { default: 1 };

// Its margins are the gaps, whose last one the list's own margin takes back. In the narrowest list, a value too
// wide for its label's line goes under the label.
const FACT = 'me-3 my-0.5 inline-flex max-w-[calc(100%-var(--spacing)*3)] min-w-0 gap-x-1 @max-xs/list:flex-wrap';

// Beside the action's float, a box takes the room that is left and cuts itself, where a line of text would drop below.
const BESIDE_ACTION = 'me-0 flex max-w-full pe-3 @max-xs/list:flex-nowrap';

// The main action beside the menu, in a box as high as the menu's button, however high its own is. In the narrowest list
// a label would leave the title no room for its words, so it ends the card on a line of its own.
const BESIDE_MENU =
    'flex h-7 items-center not-has-[:is(a,button)]:hidden has-[+:empty]:-me-1 @max-xs/list:-end-2.5 @max-xs/list:bottom-0 @max-xs/list:has-[:is(a,button):not([aria-label])]:absolute';
// Under a finger the action's target and that of a control on the last line reach past their lines, and keep apart.
const CONTENT =
    'relative block min-w-0 @max-xs/list:has-[[data-beside-menu]_:is(a,button):not([aria-label])]:pb-8 @max-xs/list:has-[[data-beside-menu]_:is(a,button):not([aria-label])]:pointer-coarse:pb-10';

type CardProps = {
    state: RowState;
    columns: Column[];
    // Without one, the columns take their places on the card.
    layout: ColumnLayout[] | undefined;
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    // Whether the cards take checkboxes, whose room a card that can't be selected keeps.
    selectable: boolean;
    // A line of its title and its badge, as an answer lists what it found. Without a badge it keeps its facts.
    isBrief?: boolean;
};

type Props = Omit<CardProps, 'state'> & {
    label: string;
    cards: RowState[];
    grid?: ResponsiveCount | null;
    loading: boolean;
    // Lines of the list's own card, which rules part, rather than a box each.
    isLines?: boolean;
};

export function cardCell(
    column: Column,
    record: ResourceRecord,
    props?: { truncate?: boolean; withoutDescription?: boolean },
) {
    return <DataCell column={column} value={record[column.name]} card {...props} />;
}

export function DataTableCards({ label, cards, grid, loading, isLines = false, ...card }: Props) {
    return (
        <GridLayout
            columns={gridColumns(grid ?? ONE_COLUMN)}
            role="list"
            aria-label={label}
            aria-busy={loading}
            className={cn(isLines ? 'gap-0' : 'gap-2', loading && 'opacity-60 transition-opacity duration-100')}
        >
            {cards.map((state) => (
                <RecordCard key={state.key} state={state} isLine={isLines} {...card} />
            ))}
        </GridLayout>
    );
}

// A record's box, which takes the clicks of the card and renders alone as the selection changes.
export function CardBox({
    state,
    isCell = false,
    className,
    children,
}: {
    state: RowState;
    // The one cell of a board's row, which carries the record's key, rather than an item of the cards' list.
    isCell?: boolean;
    className?: string;
    children: ReactNode;
}) {
    const rows = use(RowsContext)!;
    const Box = isCell ? 'div' : 'li';
    const click = (event: ReactMouseEvent<HTMLElement>) => rows.click(event, state);
    return (
        <RowContext value={state}>
            <WithSnapshot source={rows.selection} select={({ keys }) => keys.has(state.key)}>
                {(selected) => (
                    // The click only widens the target of the card's own link and checkbox, which take the keys.
                    // oxlint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-noninteractive-element-interactions
                    <Item
                        variant="outline"
                        render={<Box />}
                        role={isCell ? 'gridcell' : undefined}
                        data-record-row={isCell ? undefined : state.key}
                        data-state={selected ? 'selected' : undefined}
                        onMouseDown={click}
                        onMouseUp={click}
                        onClick={click}
                        className={cn(
                            '@container group/card relative min-w-0 content-start bg-card data-[state=selected]:border-primary has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer [&_[data-cell-values]]:min-w-0 [&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full',
                            rows.tint(state.record, 0),
                            state.clicks && 'cursor-pointer',
                            className,
                        )}
                    >
                        {children}
                    </Item>
                )}
            </WithSnapshot>
        </RowContext>
    );
}

const LINE =
    'rounded-none border-x-0 border-t-0 px-4 py-3 last:border-b-0 data-[state=selected]:border-border data-[state=selected]:bg-muted focus-visible:ring-inset';

// As a table's row does, a card renders again only when what it shows changes, and the selection renders the card's box
// and its checkbox alone.
export const RecordCard = memo(
    function RecordCard({
        state,
        columns,
        layout,
        linkColumn,
        selectable,
        isLine,
        isBrief,
    }: CardProps & { isLine: boolean }) {
        const rows = use(RowsContext)!;
        const { record } = state;
        const byName = new Map(columns.map((column) => [column.name, column]));
        const laidOut = layout?.length ? layout : undefined;
        const image = laidOut ? undefined : cardImage(columns, linkColumn);
        const places = cardPlaces(columns, linkColumn, rows.linkColumns, record);
        const line = isBrief && places.title && places.badge;
        // On the middle of a control that starts the card, which is higher than a line of text.
        const first = laidOut ? undefined : firstColumn(columns, linkColumn, rows.linkColumns, record);
        const startsWithControl = !!first && isControlColumn(first) && !!rows.edit(state, first.name);
        const checkbox = state.canSelect ? (
            <SelectRowCheckbox />
        ) : (
            selectable && <span aria-hidden="true" className="size-4 shrink-0" />
        );
        const content = (
            <>
                {/* As a row keeps its checkbox's cell, so that the card's image and lines start where the others' do. */}
                {checkbox && (
                    <ItemMedia className={cn('self-start pt-0.5', startsWithControl && 'pt-1.5 pointer-coarse:pt-3.5')}>
                        {checkbox}
                    </ItemMedia>
                )}
                {image && (
                    <ItemMedia className="self-start">
                        <CardImage column={image} value={record[image.name]} />
                    </ItemMedia>
                )}
                {/* Blocks around a float rather than flex columns, which would keep the lines under the first one beside the
                    actions too. A finger's targets reach past the buttons, so there a control on the second line stays beside them. */}
                <ItemContent className={CONTENT}>
                    <div
                        className={cn(
                            'float-end ms-2 -me-1.5 -mt-1 -mb-1.5 flex items-center has-[:is(a,button)]:min-h-7 gap-1 empty:hidden *:empty:hidden pointer-coarse:mb-1 pointer-coarse:gap-2.5',
                            startsWithControl && 'mt-0 pointer-coarse:mt-2',
                            actsOnTitleLine(places) && 'pointer-coarse:group-has-[dl_:is(a,button)]/card:mb-2',
                        )}
                    >
                        {rows.expands && rows.expandToggle(state, true)}
                        {rows.hasPrimaryAction && !laidOut && !line && actsOnTitleLine(places) && (
                            <div data-beside-menu="" className={BESIDE_MENU}>
                                {rows.actions(state, 'primary')}
                            </div>
                        )}
                        {rows.actions(state, laidOut ? 'inline' : 'menu')}
                    </div>
                    {laidOut ? (
                        laidOut.map((part, index) => (
                            <div key={index} className={cn(index > 0 && 'mt-1')}>
                                <Part part={part} columns={byName} record={record} />
                            </div>
                        ))
                    ) : (
                        <Placed places={places} state={state} isBrief={isBrief} />
                    )}
                    {rows.expansion(state)}
                </ItemContent>
            </>
        );
        return (
            <CardBox state={state} className={cn(isLine && LINE)}>
                {content}
            </CardBox>
        );
    },
    (previous, next) =>
        previous.columns === next.columns &&
        previous.layout === next.layout &&
        previous.linkColumn === next.linkColumn &&
        previous.selectable === next.selectable &&
        previous.isLine === next.isLine &&
        previous.isBrief === next.isBrief &&
        sameRow(previous.state, next.state),
);

// The card's image keeps its box whether its record has one, it loads or it fails, so that the lines of every card
// start at one place, with no broken image's glyph.
export function CardImage({ column, value }: { column: ImageColumn; value: unknown }) {
    const t = useTranslator();
    const [failed, setFailed] = useState<string | null>(null);
    const images = imagesOf(value);
    const image = images.find((shown) => shown.url);
    const file = image?.file;
    const url = image?.url ?? column.defaultUrl ?? null;
    const files = images.flatMap((shown) => shown.file ?? []);
    const { opener, viewer } = useFileViewer(files);
    const alt = imageAlt(column, image?.name);
    const height = column.size ?? 40;
    const picture = (text: string) => (
        <img
            src={url ?? undefined}
            alt={text}
            loading="lazy"
            onError={() => setFailed(url)}
            className="size-full object-cover"
        />
    );
    return (
        <span
            data-column={column.name}
            className={cn('flex shrink-0 overflow-hidden bg-muted', column.circular ? 'rounded-full' : 'rounded-md')}
            style={{ width: column.imageWidth ?? height, height }}
        >
            {url && url !== failed && file && (
                <button
                    type="button"
                    aria-label={openLabel(t, alt || file.name, 0, files.length)}
                    className={cn(OPENS_IMAGE, 'size-full focus-visible:ring-inset')}
                    {...opener(0)}
                >
                    {picture('')}
                </button>
            )}
            {url && url !== failed && !file && picture(alt)}
            {viewer}
        </span>
    );
}

function Placed({
    places,
    state,
    isBrief,
}: {
    places: ReturnType<typeof cardPlaces>;
    state: RowState;
    isBrief?: boolean;
}) {
    const rows = use(RowsContext)!;
    const { record } = state;
    const { title, badge, description, meta, under } = places;
    if (isBrief && title && badge) {
        return (
            <div className="flex min-w-0 items-center gap-3">
                <div data-column={title.name} className="min-w-0 flex-1 truncate font-medium">
                    {cardCell(title, record, { withoutDescription: true, truncate: true })}
                </div>
                <div data-column={badge.name} className="flex shrink-0">
                    <span className="sr-only">{badge.label}: </span>
                    {cardCell(badge, record)}
                </div>
            </div>
        );
    }
    // A swatch is a mark for the eye to run down a list, so its column leads the line under the title. Without such a line
    // it stays with the facts.
    const lead = under || description ? meta.find((column) => hasSwatch(column, record)) : undefined;
    const facts = meta.filter((column) => column !== lead);
    const hasAction = rows.hasPrimaryAction && !actsOnTitleLine(places);
    return (
        <>
            {title && (
                // A word longer than the card breaks at its edge: the cell's inline boxes keep to the title's width
                // rather than to their longest word. They are inline here, so that only the first line makes room for
                // the actions, but for a list, for images and colors, and for an icon's or an avatar's row.
                <div
                    data-column={title.name}
                    className="text-base/5.5 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_span:has(>svg)]:flex [&_span:not(:has(>svg),[data-cell-list],[data-cell-values],:has(>[data-slot=avatar]),[data-slot=avatar],[data-slot=avatar]_*)]:inline"
                >
                    {cardCell(title, record, { withoutDescription: true })}
                </div>
            )}
            {(under || description) && (
                // The room around it keeps a lead's target clear of the title's and the facts' own.
                <div
                    className={cn(
                        'mt-1 clear-end flex min-w-0 items-center gap-2 text-sm text-muted-foreground',
                        lead && 'pointer-coarse:py-1.5',
                    )}
                >
                    {lead && (
                        // Its control's target reaches past the line, which stays as high as its text, and its padding
                        // is the gap after it.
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
                <div className="mt-1 flex min-w-0 text-muted-foreground">
                    <DescriptionCell column={description} record={record} />
                </div>
            )}
            {/* The facts flow as text around the action's float, so that only their first line makes room for it. */}
            <div
                className={cn(
                    'min-w-0 text-sm empty:hidden',
                    (title || description) && 'mt-1 pt-1',
                    hasAction && 'flow-root pointer-coarse:pt-2',
                )}
            >
                {hasAction && (
                    // As high as the line whose middle it stands on, however high its button is.
                    <div className="float-end -me-2.5 flex h-lh items-center empty:hidden pointer-coarse:mb-3">
                        {rows.actions(state, 'primary')}
                    </div>
                )}
                {(badge || facts.length > 0) && (
                    // The gap keeps the tooltip of one line 24 px clear of a control on the next, and a link is 24 px high, as
                    // the row's controls can be right under it, on a line that stays as high as its text.
                    <dl className="-my-0.5 -me-3 [&_:has(>[data-cell-description])]:flex-row [&_:has(>[data-cell-description])]:items-baseline [&_:has(>[data-cell-description])]:gap-x-1 [&_a]:-my-1 [&_a]:min-h-6">
                        {/* First, so that the badges of a list's cards line up. */}
                        {badge && (
                            <div className={FACT}>
                                <dt className="sr-only">{badge.label}</dt>
                                <dd data-column={badge.name} className="flex min-w-0">
                                    {cardCell(badge, record)}
                                </dd>
                            </div>
                        )}
                        {facts.map((column, index) => (
                            <div
                                key={column.name}
                                className={cn(
                                    FACT,
                                    !badge && index === 0 && hasAction && BESIDE_ACTION,
                                    WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
                                )}
                            >
                                {/* An avatar or a swatch marks what the value is, as the label would. */}
                                <dt
                                    className={cn(
                                        'shrink-0 text-muted-foreground',
                                        showsMark(column, record) && 'sr-only',
                                    )}
                                >
                                    {column.label}
                                </dt>
                                {/* The value cuts its own text, so a tooltip's trigger in it keeps its hit area. */}
                                <dd data-column={column.name} className="flex min-w-0">
                                    {cardCell(column, record, { truncate: !isDateColumn(column) })}
                                </dd>
                            </div>
                        ))}
                    </dl>
                )}
            </div>
        </>
    );
}

export function DescriptionCell({ column, record }: { column: Column; record: ResourceRecord }) {
    return (
        <span data-column={column.name} className="flex min-w-0">
            <span className="sr-only">{column.label}: </span>
            {cardCell(column, record, { truncate: !isDateColumn(column) })}
        </span>
    );
}

type PartProps = {
    part: ColumnLayout;
    columns: Map<string, Column>;
    record: ResourceRecord;
};

function Part({ part, columns, record }: PartProps) {
    const parts = (components: ColumnLayout[], className?: (part: ColumnLayout) => string | undefined) =>
        components.map((component, index) => (
            <div key={index} className={cn('min-w-0', className?.(component))}>
                <Part part={component} columns={columns} record={record} />
            </div>
        ));
    switch (part.type) {
        case 'column': {
            const column = columns.get(part.name);
            if (!column) return null;
            return (
                <div data-column={column.name} className="min-w-0">
                    <span className="sr-only">{column.label}: </span>
                    {cardCell(column, record)}
                </div>
            );
        }
        case 'split':
            // A column that grows, a stack or a panel takes the room that the other parts leave.
            return (
                <div className={cn('flex gap-3', part.from ? SPLIT_FROM[part.from] : 'flex-row items-center')}>
                    {parts(part.components, (component) =>
                        component.type !== 'column' || columns.get(component.name)?.grow ? 'flex-1' : 'shrink-0',
                    )}
                </div>
            );
        case 'stack':
            return (
                <div className={cn('flex flex-col gap-1', STACK_ALIGNMENTS[part.alignment ?? 'start'])}>
                    {parts(part.components)}
                </div>
            );
        case 'panel':
            return (
                <CardPanel collapsible={part.collapsible === true} collapsed={part.collapsed === true}>
                    {parts(part.components)}
                </CardPanel>
            );
    }
}

function CardPanel({
    collapsible,
    collapsed,
    children,
}: {
    collapsible: boolean;
    collapsed: boolean;
    children: ReactNode;
}) {
    const t = useTranslator();
    const [open, setOpen] = useState(!collapsed);
    const surface = 'flex flex-col gap-2 rounded-md bg-muted p-3';
    if (!collapsible) return <div className={surface}>{children}</div>;
    return (
        <Collapsible open={open} onOpenChange={setOpen} className="flex flex-col items-start gap-2">
            <CollapsibleTrigger render={<Button type="button" variant="ghost" size="sm" className="-ms-2.75" />}>
                {t(open ? 'table.panel.hide' : 'table.panel.show')}
                <ChevronDownIcon
                    aria-hidden="true"
                    data-icon="inline-end"
                    className={open ? 'rotate-180' : undefined}
                />
            </CollapsibleTrigger>
            <CollapsibleContent className={cn(surface, 'w-full')}>{children}</CollapsibleContent>
        </Collapsible>
    );
}
