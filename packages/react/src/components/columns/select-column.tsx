import { cellState, type SelectColumn, type SelectOption } from '@halogenhq/core';
import { useId, useState, type Ref } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { fieldSurface } from '@/components/fields/control-state';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** What a cleared choice reads as, unless the column has a placeholder of its own. */
const DASH = '—';

/**
 * A select named by the column's header, which writes the record's column as an option is chosen. A disabled option
 * shows but can't be chosen, a nullable column offers to clear the choice unless it is `withoutSelectablePlaceholder`,
 * and `searchableOptions` filters the options as the user types. A relationship's options are related records, which
 * `optionsUrl` serves as the user searches.
 */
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

    if (column.searchableOptions === true)
        return (
            <CellControl error={error}>
                <Combobox<string>
                    announcement={announcement}
                    items={items.map((item) => item.value)}
                    itemToLabel={(key: string) => labels[key] ?? key}
                    value={chosen}
                    onValueChange={choose}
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
                    <ComboboxContent anchor={button}>
                        <ComboboxInput
                            autoFocus
                            showTrigger={false}
                            placeholder={t('forms.fields.select.search')}
                            aria-label={t('table.filters.search', { label: column.label })}
                            className={fieldSurface}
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
        <CellControl error={error}>
            <Select items={items} value={chosen} onValueChange={choose} disabled={disabled}>
                <SelectTrigger
                    size="sm"
                    aria-label={column.label}
                    aria-invalid={!!error}
                    className={cn('w-full', fieldSurface)}
                >
                    <SelectValue>{() => <span className="truncate">{labels[chosen] ?? placeholder}</span>}</SelectValue>
                </SelectTrigger>
                <SelectContent>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value} disabled={isDisabled(item.value)}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </CellControl>
    );
}

/**
 * A select of a related model's records, which loads them from `optionsUrl` as it opens and searches them on the server
 * as the user types. The chosen record shows by the label that its row carries, and a record the user chooses by its
 * option's label.
 */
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
    const cleared: SelectOption[] = clearable ? [{ value: '', label: placeholder }] : [];
    const items = [...cleared, ...related.options];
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

    return (
        <CellControl error={error}>
            <Combobox<string>
                {...related.props}
                announcement={announcement}
                items={items.map((item) => item.value)}
                itemToLabel={labelFor}
                value={chosen}
                onValueChange={choose}
                onOpenChangeComplete={(open: boolean) => {
                    if (!open) button?.focus();
                }}
                disabled={disabled || optionsUrl === undefined}
            >
                <CellTrigger ref={setButton} label={column.label} value={labelFor(chosen)} invalid={!!error} />
                <ComboboxContent anchor={button}>
                    {column.searchableOptions === true && (
                        <ComboboxInput
                            autoFocus
                            showTrigger={false}
                            placeholder={t('forms.fields.select.search')}
                            aria-label={t('table.filters.search', { label: column.label })}
                            className={fieldSurface}
                        />
                    )}
                    <ComboboxEmpty>
                        {(state) =>
                            state.loading
                                ? t('forms.fields.select.searching')
                                : related.failed
                                  ? t('forms.fields.select.failed')
                                  : t('forms.fields.select.empty')
                        }
                    </ComboboxEmpty>
                    <ComboboxList>
                        {(key: string) => (
                            <ComboboxItem key={key} value={key} label={labelFor(key)}>
                                <span className="truncate">{labelFor(key)}</span>
                            </ComboboxItem>
                        )}
                    </ComboboxList>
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
                <Button
                    variant="outline"
                    size="sm"
                    className={cn('w-full justify-between border-input bg-transparent font-normal', fieldSurface)}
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
