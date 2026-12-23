import { cellState, type SelectColumn, type SelectOption } from '@halogenhq/core';
import { useId, useState, type Ref } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { quietSurface } from '@/components/fields/control-state';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import { PopupSearch } from '@/components/patterns/popup-search';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { SelectButton } from '@/components/patterns/select';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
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

function OptionsCell({ column, value, write }: ColumnCellProps<SelectColumn>) {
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
    const labels = Object.fromEntries(items.map((item) => [item.value, item.label]));
    const isDisabled = (option: string) => column.disabledOptions?.includes(option) ?? false;
    const choose = (next: string | null) => {
        const key = next ?? '';
        if (key !== chosen) save(key === '' ? null : key);
    };

    if (disabled) return <ReadOnlyChoice label={labels[chosen] ?? placeholder} />;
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
                <SelectTrigger
                    size="sm"
                    aria-label={column.label}
                    aria-invalid={!!error}
                    className={cn(
                        'w-full group-hover/row:border-input dark:group-hover/row:border-input pointer-fine:-ms-2 pointer-fine:w-[calc(100%+--spacing(2))] pointer-fine:ps-2',
                        quietSurface,
                    )}
                >
                    <SelectValue>{() => <span className="truncate">{labels[chosen] ?? placeholder}</span>}</SelectValue>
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
function ReadOnlyChoice({ label }: { label: string }) {
    return <span className="block truncate">{label}</span>;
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

    if (disabled) return <ReadOnlyChoice label={labelFor(chosen)} />;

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
                <CellTrigger ref={setButton} label={column.label} value={labelFor(chosen)} invalid={!!error} />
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

// The column names the button. Its current choice describes it, so a change of value doesn't rename the control.
function CellTrigger({
    ref,
    label,
    value,
    invalid,
}: {
    ref: Ref<HTMLButtonElement>;
    label: string;
    value: string;
    invalid: boolean;
}) {
    const valueId = useId();
    return (
        <ComboboxTrigger
            ref={ref}
            aria-describedby={valueId}
            aria-invalid={invalid}
            render={
                <SelectButton
                    size="sm"
                    className={cn(
                        'group-hover/row:border-input dark:group-hover/row:border-input pointer-fine:-ms-2 pointer-fine:w-[calc(100%+--spacing(2))] pointer-fine:ps-2',
                        quietSurface,
                    )}
                />
            }
        >
            <span className="sr-only">{label}</span>
            <span id={valueId} aria-hidden="true" className="truncate">
                {value}
            </span>
        </ComboboxTrigger>
    );
}
