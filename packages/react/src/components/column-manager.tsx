import {
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    orderedColumns,
    withMoved,
    withPinned,
    withVisibility,
    withWidth,
    type Column,
    type ColumnManagerLayout,
    type TableDensity,
    type TableLayout,
} from '@halogenhq/core';
import { ArrowDownIcon, ArrowUpIcon, Columns3Icon, PinIcon } from 'lucide-react';
import { useEffect, useEffectEvent, useId, useRef, useState, type ComponentProps, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Separator } from '@/components/ui/separator';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** How much an arrow key in a column's width field changes it, in pixels. */
const WIDTH_STEP = 16;

/** The classes that list the columns in the number of columns the table asks for, as the manager has room for them. */
const GRID_COLUMNS: Record<number, string> = {
    1: '',
    2: '@xl:grid-cols-2',
    3: '@xl:grid-cols-2 @4xl:grid-cols-3',
    4: '@xl:grid-cols-2 @4xl:grid-cols-3 @6xl:grid-cols-4',
};

/** The dropdown's width for each number of columns, from the panel's container widths, within the room beside it. */
const DROPDOWN_WIDTHS: Record<number, string> = {
    1: 'w-sm',
    2: 'w-3xl',
    3: 'w-5xl',
    4: 'w-7xl',
};

/** The modal's width for each number of columns. */
const MODAL_WIDTHS: Record<number, string> = {
    1: 'sm:max-w-md',
    2: 'sm:max-w-3xl',
    3: 'sm:max-w-5xl',
    4: 'sm:max-w-7xl',
};

type Props = {
    /** The schema's columns. */
    columns: Column[];
    layout: TableLayout;
    /** The layout that the viewer hasn't changed, which Reset returns to. */
    defaultLayout: TableLayout;
    /** Where the manager opens, and in how many columns it lists the table's. */
    managerLayout?: ColumnManagerLayout;
    managerColumns?: number;
    /** The width that a column renders at, in pixels, which pinning it keeps. */
    measure: (id: string) => number | undefined;
    /** The column that names each row, which the table keeps after the pinned ones while the viewer doesn't pin it. */
    title?: string;
    onApply: (layout: TableLayout) => void;
    className?: string;
};

/**
 * The viewer's own layout of a table: each toggleable column shown or hidden, each column pinned at the start or not,
 * moved up or down and given a width, and the rows' density. The changes wait in a draft until Apply, so the table
 * doesn't jump at each click, and Reset returns the draft to the table's own layout. Apply closes the manager and
 * hands the table the draft once it has closed, so the table's new layout renders after the manager's exit rather
 * than during it, which a slow device would otherwise spend on the table while the manager stays on the page. It opens as a dropdown, or as a
 * modal for a table with many columns. Every control is a button, a checkbox or a field, so a pointer, a keyboard and a
 * screen reader can each change all of it, and each icon's button shows its name on hover and focus. The columns show
 * in the table's order, with the title that the table keeps in view after the pinned ones, as kept.
 */
export function ColumnManager({
    columns,
    layout,
    defaultLayout,
    managerLayout,
    managerColumns = 1,
    measure,
    title,
    onApply,
    className,
}: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const [draft, setDraft] = useState(layout);
    const applied = useRef<TableLayout | null>(null);
    const change = (next: boolean) => {
        if (next) setDraft(layout);
        setOpen(next);
    };
    const apply = () => {
        applied.current = draft;
        setOpen(false);
    };
    const flush = () => {
        const next = applied.current;
        applied.current = null;
        if (next) onApply(next);
    };
    const complete = (next: boolean) => {
        if (!next) flush();
    };
    // A manager that leaves the page before its exit ends, with the View it sits in, still applies its draft.
    const leave = useEffectEvent(flush);
    useEffect(() => () => leave(), []);
    const trigger = (
        <Button variant="outline" className={className}>
            <Columns3Icon />
            {t('table.columns')}
        </Button>
    );
    const body = (
        <Draft
            columns={columns}
            draft={draft}
            gridColumns={managerColumns}
            measure={measure}
            title={title}
            onChange={setDraft}
        />
    );
    const buttons = (
        <Buttons
            isDefault={same(draft, defaultLayout)}
            isChanged={!same(draft, layout)}
            onReset={() => setDraft(defaultLayout)}
            onApply={apply}
        />
    );

    if (managerLayout === 'modal') {
        return (
            <ResponsiveDialog open={open} onOpenChange={change} onOpenChangeComplete={complete}>
                <Button variant="outline" className={className} aria-haspopup="dialog" onClick={() => change(true)}>
                    <Columns3Icon />
                    {t('table.columns')}
                </Button>
                <ResponsiveDialogContent className={cn('@container', MODAL_WIDTHS[managerColumns])}>
                    <DialogHeader>
                        <DialogTitle>{t('table.columns')}</DialogTitle>
                    </DialogHeader>
                    {body}
                    <DialogFooter>{buttons}</DialogFooter>
                </ResponsiveDialogContent>
            </ResponsiveDialog>
        );
    }
    return (
        <Popover open={open} onOpenChange={change} onOpenChangeComplete={complete}>
            <PopoverTrigger render={trigger} />
            <PopoverContent
                align="end"
                className={cn('@container max-w-(--available-width) gap-3', DROPDOWN_WIDTHS[managerColumns])}
            >
                {body}
                <Separator />
                {buttons}
            </PopoverContent>
        </Popover>
    );
}

type DraftProps = {
    columns: Column[];
    draft: TableLayout;
    gridColumns: number;
    measure: (id: string) => number | undefined;
    title?: string;
    onChange: (layout: TableLayout) => void;
};

/**
 * The draft's columns, in the order they show, then its density. The title that the table keeps after the pinned
 * columns shows there, pinned, and neither pins nor moves.
 */
function Draft({ columns, draft, gridColumns, measure, title, onChange }: DraftProps) {
    const t = useTranslator();
    const id = useId();
    const byName = new Map(columns.map((column) => [column.name, column]));
    const names = columns.map((column) => column.name);
    const kept = title !== undefined && names.includes(title) && !draft.pinned.includes(title) ? title : undefined;
    const ordered = withKept(orderedColumns(draft, names), draft.pinned, kept);
    const movable = names.filter((name) => name !== kept);
    return (
        <>
            <ul className={cn('grid gap-x-6 gap-y-1', GRID_COLUMNS[gridColumns])} aria-label={t('table.columns')}>
                {ordered.map((name, index) => {
                    const column = byName.get(name)!;
                    const isKept = name === kept;
                    const pinned = isKept || draft.pinned.includes(name);
                    // A pinned column moves among the pinned ones, and any other among the rest.
                    const group = ordered.filter(
                        (other) => other !== kept && draft.pinned.includes(other) === draft.pinned.includes(name),
                    );
                    const place = group.indexOf(name);
                    return (
                        <li key={name} data-column={name} className="flex items-center gap-2">
                            <Checkbox
                                id={`${id}-${index}`}
                                checked={draft.columnVisibility[name] !== false}
                                disabled={!column.toggleable}
                                onCheckedChange={(checked) => onChange(withVisibility(draft, name, checked === true))}
                            />
                            <Label htmlFor={`${id}-${index}`} className="min-w-0 flex-1 truncate font-normal">
                                {column.label}
                            </Label>
                            <WidthField
                                width={draft.columnSizing[name]}
                                label={t('table.layout.width', { label: column.label })}
                                placeholder={t('table.layout.auto')}
                                onChange={(width) => onChange(withWidth(draft, name, width))}
                            />
                            <IconButton
                                label={t('table.layout.pin', { label: column.label })}
                                aria-pressed={pinned}
                                disabled={isKept}
                                onClick={() => onChange(withPinned(draft, name, !pinned, measure(name)))}
                            >
                                <PinIcon className={pinned ? 'text-primary-text' : 'text-muted-foreground'} />
                            </IconButton>
                            <IconButton
                                label={t('table.layout.move_up', { label: column.label })}
                                disabled={isKept || place === 0}
                                onClick={() => onChange(withMoved(draft, movable, name, -1))}
                            >
                                <ArrowUpIcon />
                            </IconButton>
                            <IconButton
                                label={t('table.layout.move_down', { label: column.label })}
                                disabled={isKept || place === group.length - 1}
                                onClick={() => onChange(withMoved(draft, movable, name, 1))}
                            >
                                <ArrowDownIcon />
                            </IconButton>
                        </li>
                    );
                })}
            </ul>
            <ToggleGroup
                aria-label={t('table.layout.density')}
                variant="outline"
                size="sm"
                spacing={0}
                deselectable={false}
                value={[draft.density]}
                onValueChange={([next]) => onChange({ ...draft, density: next as TableDensity })}
            >
                <ToggleGroupItem value="compact">{t('table.layout.compact')}</ToggleGroupItem>
                <ToggleGroupItem value="comfortable">{t('table.layout.comfortable')}</ToggleGroupItem>
            </ToggleGroup>
        </>
    );
}

/** The columns in `ordered` with `kept`, when the table keeps one, right after the `pinned` ones. */
function withKept(ordered: string[], pinned: string[], kept: string | undefined) {
    if (kept === undefined) return ordered;
    const rest = ordered.filter((name) => name !== kept);
    const at = rest.filter((name) => pinned.includes(name)).length;
    return [...rest.slice(0, at), kept, ...rest.slice(at)];
}

/**
 * A button that shows only its icon, named by `label`, which its tooltip shows on hover and focus, disabled ones
 * included, which keep the focus so that their tooltip shows.
 */
function IconButton({
    label,
    children,
    ...props
}: ComponentProps<typeof Button> & { label: string; children: ReactNode }) {
    return (
        <Tooltip type="label">
            <TooltipTrigger
                render={<Button variant="ghost" size="icon-sm" aria-label={label} focusableWhenDisabled {...props} />}
            >
                {children}
            </TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
        </Tooltip>
    );
}

type ButtonsProps = { isDefault: boolean; isChanged: boolean; onReset: () => void; onApply: () => void };

/** Reset, which the table's own layout disables, and Apply, which an unchanged draft disables. */
function Buttons({ isDefault, isChanged, onReset, onApply }: ButtonsProps): ReactNode {
    const t = useTranslator();
    return (
        <div className="flex items-center justify-end gap-2">
            <Button variant="ghost" size="sm" disabled={isDefault} onClick={onReset}>
                {t('table.layout.reset')}
            </Button>
            <Button size="sm" disabled={!isChanged} onClick={onApply}>
                {t('table.layout.apply')}
            </Button>
        </div>
    );
}

/** Whether two layouts lay the table out alike. */
function same(one: TableLayout, other: TableLayout) {
    return JSON.stringify(one) === JSON.stringify(other);
}

type WidthFieldProps = {
    width: number | undefined;
    label: string;
    placeholder: string;
    onChange: (width: number | undefined) => void;
};

/**
 * A column's width in pixels, which goes into the draft on Enter or when the field loses the focus. An empty field
 * gives the column its own width again.
 */
function WidthField({ width, label, placeholder, onChange }: WidthFieldProps) {
    const [typed, setTyped] = useState<string | null>(null);
    const commit = () => {
        if (typed === null) return;
        const value = Number(typed);
        onChange(typed.trim() === '' || !Number.isFinite(value) ? undefined : value);
        setTyped(null);
    };
    return (
        <Input
            type="number"
            inputMode="numeric"
            min={MIN_COLUMN_WIDTH}
            max={MAX_COLUMN_WIDTH}
            step={WIDTH_STEP}
            aria-label={label}
            placeholder={placeholder}
            value={typed ?? (width === undefined ? '' : String(width))}
            onValueChange={setTyped}
            onBlur={commit}
            onKeyDown={(event) => event.key === 'Enter' && commit()}
            className="h-(--control-h-sm) w-20 px-2 text-xs"
        />
    );
}
