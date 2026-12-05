import { ArrowDownIcon, ArrowUpIcon, Columns3Icon, PinIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Separator } from '@/components/ui/separator';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useTranslator } from '@/lib/i18n';
import { MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, type Density, type TableLayout } from '@/lib/table-layout';
import type { Column } from '@/types';

/** The parts of a TanStack column, with the visibility feature, that the manager drives. */
export type ManagedColumn = {
    id: string;
    getCanHide: () => boolean;
    getIsVisible: () => boolean;
    toggleVisibility: (value?: boolean) => void;
};

/** How much an arrow key in a column's width field changes it, in pixels. */
const WIDTH_STEP = 16;

type Props = {
    /** The table's columns that the schema declares, in the order they show: the pinned ones first. */
    columns: ManagedColumn[];
    /** The schema's columns by name. */
    labels: Map<string, Column>;
    layout: TableLayout;
    /** Whether the layout differs from the default one, which Reset returns to. */
    isChanged: boolean;
    onPin: (id: string, pinned: boolean) => void;
    onMove: (id: string, offset: -1 | 1) => void;
    /** Gives the column a width in pixels, or its own width again. */
    onResize: (id: string, width: number | undefined) => void;
    onDensityChange: (density: Density) => void;
    onReset: () => void;
    className?: string;
};

/**
 * The viewer's own layout of a table: each column shown or hidden, pinned at the start or not, moved up or down and
 * given a width, and the rows' density. Every control is a button, a checkbox or a field, so a pointer, a keyboard and
 * a screen reader can each change all of it.
 */
export function ColumnManager({
    columns,
    labels,
    layout,
    isChanged,
    onPin,
    onMove,
    onResize,
    onDensityChange,
    onReset,
    className,
}: Props) {
    const t = useTranslator();
    const id = useId();
    return (
        <Popover>
            <PopoverTrigger render={<Button variant="outline" className={className} />}>
                <Columns3Icon />
                {t('table.columns')}
            </PopoverTrigger>
            <PopoverContent align="end" className="w-96 gap-3">
                <ul className="flex flex-col gap-1" aria-label={t('table.columns')}>
                    {columns.map((column, index) => {
                        const label = labels.get(column.id)?.label ?? column.id;
                        const pinned = layout.pinned.includes(column.id);
                        // A pinned column moves among the pinned ones, and any other among the rest.
                        const group = columns.filter((other) => layout.pinned.includes(other.id) === pinned);
                        const place = group.indexOf(column);
                        return (
                            <li key={column.id} data-column={column.id} className="flex items-center gap-2">
                                <Checkbox
                                    id={`${id}-${index}`}
                                    checked={column.getIsVisible()}
                                    disabled={!column.getCanHide()}
                                    onCheckedChange={(checked) => column.toggleVisibility(checked)}
                                />
                                <Label htmlFor={`${id}-${index}`} className="min-w-0 flex-1 truncate font-normal">
                                    {label}
                                </Label>
                                <WidthField
                                    width={layout.columnSizing[column.id]}
                                    label={t('table.layout.width', { label })}
                                    placeholder={t('table.layout.auto')}
                                    onChange={(width) => onResize(column.id, width)}
                                />
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    aria-label={t('table.layout.pin', { label })}
                                    aria-pressed={pinned}
                                    onClick={() => onPin(column.id, !pinned)}
                                >
                                    <PinIcon className={pinned ? 'text-primary-text' : 'text-muted-foreground'} />
                                </Button>
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    aria-label={t('table.layout.move_up', { label })}
                                    disabled={place === 0}
                                    onClick={() => onMove(column.id, -1)}
                                >
                                    <ArrowUpIcon />
                                </Button>
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    aria-label={t('table.layout.move_down', { label })}
                                    disabled={place === group.length - 1}
                                    onClick={() => onMove(column.id, 1)}
                                >
                                    <ArrowDownIcon />
                                </Button>
                            </li>
                        );
                    })}
                </ul>
                <Separator />
                <div className="flex items-center justify-between gap-2">
                    <ToggleGroup
                        aria-label={t('table.layout.density')}
                        variant="outline"
                        size="sm"
                        spacing={0}
                        value={[layout.density]}
                        onValueChange={([next]) => next && onDensityChange(next as Density)}
                    >
                        <ToggleGroupItem value="compact">{t('table.layout.compact')}</ToggleGroupItem>
                        <ToggleGroupItem value="comfortable">{t('table.layout.comfortable')}</ToggleGroupItem>
                    </ToggleGroup>
                    <Button variant="ghost" size="sm" disabled={!isChanged} onClick={onReset}>
                        {t('table.layout.reset')}
                    </Button>
                </div>
            </PopoverContent>
        </Popover>
    );
}

type WidthFieldProps = {
    width: number | undefined;
    label: string;
    placeholder: string;
    onChange: (width: number | undefined) => void;
};

/**
 * A column's width in pixels, which applies on Enter or when the field loses the focus, so that the column doesn't
 * jump while a number is typed. An empty field gives the column its own width again.
 */
function WidthField({ width, label, placeholder, onChange }: WidthFieldProps) {
    const [draft, setDraft] = useState<string | null>(null);
    const commit = () => {
        if (draft === null) return;
        const value = Number(draft);
        onChange(draft.trim() === '' || !Number.isFinite(value) ? undefined : value);
        setDraft(null);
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
            value={draft ?? width ?? ''}
            onChange={(event) => setDraft(event.target.value)}
            onBlur={commit}
            onKeyDown={(event) => event.key === 'Enter' && commit()}
            className="h-(--control-h-sm) w-20 px-2 text-xs"
        />
    );
}
