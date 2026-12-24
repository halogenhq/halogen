import {
    cellState,
    chartColor,
    type Color,
    type ResourceRecord,
    type SelectColumn,
    type SelectOption,
} from '@halogenhq/core';
import { SelectTrigger } from '@ui-sdk/react/select';
import { ChevronDownIcon } from 'lucide-react';
import { useId, useState, type Ref } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import { PopupSearch } from '@/components/patterns/popup-search';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { Button, type ButtonProps } from '@/components/patterns/button';
import { Select, SelectContent, SelectGroup, SelectItem, SelectValue } from '@/components/ui/select';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { useTranslator } from '@/lib/i18n';

// What a cleared choice reads as, unless the column has a placeholder of its own.
const DASH = '—';

// A cell's trigger is as narrow as its value, so its popup takes its options' width: at least the trigger's, at most the
// room beside it, where a long label ends in an ellipsis.
const POPUP = 'w-max min-w-(--anchor-width) max-w-(--available-width)';

export function SelectColumnCell({
    column,
    value,
    record,
    write,
    optionsUrl,
}: ColumnCellProps<SelectColumn> & { optionsUrl?: string }) {
    if (column.relationship)
        return <RelationshipCell column={column} value={value} record={record} write={write} optionsUrl={optionsUrl} />;
    return <OptionsCell column={column} value={value} record={record} write={write} />;
}

function OptionsCell({ column, value, record, write }: ColumnCellProps<SelectColumn>) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const { error, save, disabled } = useCellWrite(write);
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const [query, setQuery] = useState('');
    const placeholder = column.placeholder ?? DASH;
    const clearable = column.nullable === true && column.withoutSelectablePlaceholder !== true;
    const options = column.options ?? [];
    const items = [...(clearable ? [{ value: '', label: placeholder }] : []), ...options];
    const chosen = value === null || value === undefined ? '' : String(value);
    const swatch = useSwatch(record, column.name, chosen);
    const labels = Object.fromEntries(items.map((item) => [item.value, item.label]));
    const isDisabled = (option: string) => column.disabledOptions?.includes(option) ?? false;
    const choose = (next: string | null) => {
        const key = next ?? '';
        if (key !== chosen) save(key === '' ? null : key);
    };

    if (disabled) return <ReadOnlyChoice label={labels[chosen] ?? placeholder} swatch={swatch} />;
    if (column.searchableOptions === true)
        return (
            <CellControl error={error} fills>
                <Combobox<string>
                    announcement={announcement}
                    items={items.map((item) => item.value)}
                    itemToLabel={(key: string) => labels[key] ?? key}
                    value={chosen}
                    onValueChange={choose}
                    // The search is the popup's, so it starts empty at each opening, and the focus goes back to the cell.
                    query={query}
                    onQueryChange={setQuery}
                    onOpenChange={(open: boolean) => {
                        if (open) setQuery('');
                    }}
                    onOpenChangeComplete={(open: boolean) => {
                        if (!open) button?.focus();
                    }}
                    disabled={disabled}
                >
                    <CellTrigger
                        ref={setButton}
                        label={column.label}
                        value={labels[chosen] ?? placeholder}
                        swatch={swatch}
                        invalid={!!error}
                    />
                    <ComboboxContent anchor={button} className={POPUP}>
                        <PopupSearch
                            label={t('table.filters.search', { label: column.label })}
                            placeholder={t('forms.fields.select.search')}
                        />
                        <ComboboxEmpty>{t('forms.fields.select.empty')}</ComboboxEmpty>
                        <ComboboxList>
                            {(key: string) => (
                                <ComboboxItem key={key} value={key} label={labels[key]} disabled={isDisabled(key)}>
                                    <span className="truncate">{labels[key]}</span>
                                </ComboboxItem>
                            )}
                        </ComboboxList>
                    </ComboboxContent>
                </Combobox>
            </CellControl>
        );

    return (
        <CellControl error={error} fills>
            <Select items={items} value={chosen} onValueChange={choose} disabled={disabled}>
                <SelectTrigger aria-label={column.label} aria-invalid={!!error} render={<CellButton />}>
                    <SelectValue className="items-center gap-1.5">
                        {() => (
                            <>
                                <Swatch color={swatch} />
                                <span className="truncate">{labels[chosen] ?? placeholder}</span>
                            </>
                        )}
                    </SelectValue>
                    <ChevronDownIcon aria-hidden="true" />
                </SelectTrigger>
                <SelectContent className={POPUP}>
                    <SelectGroup>
                        {items.map((item) => (
                            <SelectItem key={item.value} value={item.value} disabled={isDisabled(item.value)}>
                                {item.label}
                            </SelectItem>
                        ))}
                    </SelectGroup>
                </SelectContent>
            </Select>
        </CellControl>
    );
}

// A cell that the user can't change reads as its choice, not as a select that does nothing.
function ReadOnlyChoice({ label, swatch }: { label: string; swatch: Color | undefined }) {
    return (
        <span className="flex min-w-0 items-center gap-1.5">
            <Swatch color={swatch} />
            <span className="truncate">{label}</span>
        </span>
    );
}

// Loads the options as it opens, and searches them on the server. The chosen record shows by the label that its row
// carries.
function RelationshipCell({
    column,
    value,
    record,
    write,
    optionsUrl,
}: ColumnCellProps<SelectColumn> & { optionsUrl?: string }) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const { error, save, disabled } = useCellWrite(write);
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const placeholder = column.placeholder ?? DASH;
    const clearable = column.nullable === true && column.withoutSelectablePlaceholder !== true;
    const chosen = value === null || value === undefined ? '' : String(value);
    const swatch = useSwatch(record, column.name, chosen);
    const label = cellState(record, column.name)?.label;
    // Every record the cell has shown keeps its label, so a failed write's rollback, which restores the key alone, and
    // a search whose results leave the chosen record out still name it. A reload's label is the server's for the key
    // that the row then holds.
    const [known, setKnown] = useState<Record<string, string>>(() =>
        chosen === '' || label === undefined ? {} : { [chosen]: label },
    );
    const [served, setServed] = useState(label);
    if (label !== served) {
        setServed(label);
        if (chosen !== '' && label !== undefined) setKnown({ ...known, [chosen]: label });
    }
    const related = useRelatedSearch(
        { url: optionsUrl ?? '', preload: false, params: {} },
        chosen === '' ? [] : [{ value: chosen, label: known[chosen] ?? label ?? chosen }],
    );
    const [query, setQuery] = useState('');
    const cleared: SelectOption[] = clearable ? [{ value: '', label: placeholder }] : [];
    const items = [...(query === '' ? cleared : []), ...related.options];
    const labelFor = (key: string) => {
        if (key === '') return placeholder;
        const option = related.options.find((candidate) => candidate.value === key)?.label;
        return key === chosen ? (known[key] ?? label ?? option ?? key) : (option ?? known[key] ?? key);
    };
    const choose = (next: string | null) => {
        const key = next ?? '';
        const option = related.options.find((candidate) => candidate.value === key);
        if (option) setKnown((labels) => ({ ...labels, [option.value]: option.label }));
        if (key !== chosen) save(key === '' ? null : key);
    };

    const loading = related.props.status === 'loading';
    const message = loading
        ? t('forms.fields.select.searching')
        : related.failed
          ? t('forms.fields.select.failed')
          : t('forms.fields.select.empty');

    if (disabled) return <ReadOnlyChoice label={labelFor(chosen)} swatch={swatch} />;

    return (
        <CellControl error={error} fills>
            <Combobox<string>
                {...related.props}
                announcement={announcement}
                items={items.map((item) => item.value)}
                itemToLabel={labelFor}
                value={chosen}
                onValueChange={choose}
                // The search is the popup's, so it starts empty at each opening, and the server searches what it holds.
                query={query}
                onQueryChange={(search: string, details: { reason: string; composing?: boolean }) => {
                    setQuery(search);
                    related.props.onQueryChange(search, details);
                }}
                onOpenChange={(open: boolean) => {
                    related.props.onOpenChange(open);
                    if (!open || query === '') return;
                    setQuery('');
                    related.props.onQueryChange('', { reason: 'input-change' });
                }}
                onOpenChangeComplete={(open: boolean) => {
                    if (!open) button?.focus();
                }}
                disabled={disabled || optionsUrl === undefined}
            >
                <CellTrigger
                    ref={setButton}
                    label={column.label}
                    value={labelFor(chosen)}
                    swatch={swatch}
                    invalid={!!error}
                />
                <ComboboxContent anchor={button} className={POPUP}>
                    {column.searchableOptions === true && (
                        <PopupSearch
                            label={t('table.filters.search', { label: column.label })}
                            placeholder={t('forms.fields.select.search')}
                        />
                    )}
                    <ComboboxEmpty>{message}</ComboboxEmpty>
                    <ComboboxList>
                        {(key: string) => (
                            <ComboboxItem key={key} value={key} label={labelFor(key)}>
                                <span className="truncate">{labelFor(key)}</span>
                            </ComboboxItem>
                        )}
                    </ComboboxList>
                    {items.length > 0 && (related.failed || (loading && related.options.length === 0)) && (
                        <ComboboxNote>{message}</ComboboxNote>
                    )}
                </ComboboxContent>
            </Combobox>
        </CellControl>
    );
}

// A choice that the user makes shows before the server colors it, so a swatch leaves with the value that it came with.
function useSwatch(record: ResourceRecord, name: string, chosen: string) {
    const state = cellState(record, name);
    const [served, setServed] = useState({ state, chosen });
    if (state !== served.state) setServed({ state, chosen });
    return chosen === served.chosen ? state?.color : undefined;
}

function Swatch({ color }: { color: Color | undefined }) {
    if (!color) return null;
    return (
        <span
            aria-hidden="true"
            className="size-2 shrink-0 rounded-[2px]"
            style={{ background: chartColor(color, 0) }}
        />
    );
}

// A column of selects would be a column of boxes, so a cell's trigger is a ghost button that starts its text where the
// cells of the other columns do.
function CellButton(props: ButtonProps) {
    return (
        <Button
            {...props}
            variant="ghost"
            className="-ms-2.75 h-7 w-[calc(100%+--spacing(2.75))] justify-between font-normal"
        />
    );
}

// The column names the button. Its current choice describes it, so a change of value doesn't rename the control.
function CellTrigger({
    ref,
    label,
    value,
    swatch,
    invalid,
}: {
    ref: Ref<HTMLButtonElement>;
    label: string;
    value: string;
    swatch: Color | undefined;
    invalid: boolean;
}) {
    const valueId = useId();
    return (
        <ComboboxTrigger ref={ref} aria-describedby={valueId} aria-invalid={invalid} render={<CellButton />}>
            <span className="sr-only">{label}</span>
            <span className="flex min-w-0 items-center gap-1.5">
                <Swatch color={swatch} />
                <span id={valueId} aria-hidden="true" className="truncate">
                    {value}
                </span>
            </span>
        </ComboboxTrigger>
    );
}
