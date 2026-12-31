import {
    errorId,
    holdsNested,
    isBlankText,
    keyFaults,
    keyValueOf,
    keyValuePairs,
    sameJson,
    type FieldProps,
    type KeyValue,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { PlusIcon, Trash2Icon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { ItemButton } from '@/components/fields/item-button';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import {
    SortableButtons,
    SortableHandle,
    SortableInstructions,
    SortableItem,
    SortableList,
} from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useItemFocus } from '@/hooks/use-item-focus';
import { useOfferBack } from '@/hooks/use-offer-back';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// `stored` marks a pair that the value held, whose key `withoutEditingKeys` keeps. Its own `id` keeps the row's inputs
// and their focus as the rows before it go or move.
type Row = { id: number; key: string; value: string; stored?: boolean };

let lastRow = 0;

// The value holds the rows that have a key, a key once with its last row's value, as an object, or as a list in the
// rows' order where the field is `reorderable`. A row being typed keeps its place while its key is empty or repeats
// another, which it says. Pairs that hold a list or an object can't change.
export function KeyValueField(props: FieldProps<KeyValue>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { keyPlaceholder, valuePlaceholder } = component;
    const readOnly = !!component.readOnly || holdsNested(value);
    const { withoutAdding, withoutDeleting, withoutEditingKeys, withoutEditingValues } = component;
    const t = useTranslator();
    const keyLabel = component.keyLabel ?? t('forms.fields.key_value.key');
    const valueLabel = component.valueLabel ?? t('forms.fields.key_value.value');
    const ordered = !!component.reorderable;
    const [rows, setRows] = useRows(value, ordered);
    const locked = disabled || readOnly;
    const sortable = ordered && !locked;
    const buttons = sortable && !component.withoutReorderingButtons;
    const deletable = !locked && !withoutDeleting;
    const instructions = useId();

    const write = (next: Row[]) => {
        setRows(next);
        onChange(toValue(next, ordered));
    };
    const { root, focusAdded, focusAfter } = useItemFocus(rows.map(({ id }) => String(id)));
    const offerBack = useOfferBack<Row>((index, row) => {
        focusAdded(String(row.id));
        write([...rows.slice(0, index), row, ...rows.slice(index)]);
    });
    const add = () => {
        const row = { id: (lastRow += 1), key: '', value: '' };
        focusAdded(String(row.id));
        setRows([...rows, row]);
    };
    const remove = (index: number) => {
        focusAfter(index);
        write(rows.filter((_, other) => other !== index));
        offerBack(index, rows[index], nameOf(rows[index], index));
    };
    const nameOf = (row: Row, index: number) =>
        isBlankText(row.key) ? t('forms.fields.key_value.row', { position: index + 1 }) : row.key;

    const faults = locked ? [] : keyFaults(rows.map((row) => [row.key, row.value]));

    const line = (row: Row, index: number) => {
        const keyLocked = readOnly || (!!withoutEditingKeys && !!row.stored);
        const fault = faults[index];
        const faultId = errorId(`${id}-row-${row.id}`);
        const cells = (
            <>
                {sortable && (
                    <SortableHandle value={String(row.id)} label={nameOf(row, index)} instructions={instructions} />
                )}
                <Input
                    id={index === 0 ? id : undefined}
                    value={row.key}
                    placeholder={keyPlaceholder ?? undefined}
                    disabled={disabled}
                    readOnly={keyLocked || undefined}
                    onChange={(event) => write(replace(rows, index, { ...row, key: event.target.value }))}
                    onBlur={onBlur}
                    aria-label={`${keyLabel} ${index + 1}`}
                    aria-invalid={!!error || !!fault}
                    aria-describedby={[ariaDescribedBy, fault && faultId].filter(Boolean).join(' ') || undefined}
                />
                <Input
                    value={row.value}
                    placeholder={valuePlaceholder ?? undefined}
                    disabled={disabled}
                    readOnly={readOnly || !!withoutEditingValues || undefined}
                    onChange={(event) => write(replace(rows, index, { ...row, value: event.target.value }))}
                    onBlur={onBlur}
                    aria-label={`${valueLabel} ${index + 1}`}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
                {/* A row that has no room for the buttons folds them into a menu. */}
                {buttons && (
                    <div className="@md:hidden">
                        <MovesMenu title={nameOf(row, index)}>
                            <SortableMoves value={String(row.id)} />
                            {deletable && (
                                <DropdownMenuItem onClick={() => remove(index)}>
                                    {t('forms.fields.key_value.remove')}
                                </DropdownMenuItem>
                            )}
                        </MovesMenu>
                    </div>
                )}
                <div className={cn('flex items-center gap-1', buttons && '@max-md:hidden')}>
                    {buttons && <SortableButtons value={String(row.id)} label={nameOf(row, index)} />}
                    {deletable && (
                        <ItemButton
                            label={`${t('forms.fields.key_value.remove')} ${index + 1}`}
                            size="icon"
                            onClick={() => remove(index)}
                        >
                            <Trash2Icon aria-hidden="true" />
                        </ItemButton>
                    )}
                </div>
                {fault && (
                    <FieldError id={faultId} className={sortable ? 'col-start-2 -col-end-1' : 'col-span-full'}>
                        {t(`forms.fields.key_value.${fault}`)}
                    </FieldError>
                )}
            </>
        );
        const className = 'col-span-full grid grid-cols-subgrid items-center';
        return sortable ? (
            <SortableItem key={row.id} value={String(row.id)} data-item="" className={className}>
                {cells}
            </SortableItem>
        ) : (
            <div key={row.id} data-item="" className={className}>
                {cells}
            </div>
        );
    };

    const heading = (
        <div aria-hidden="true" className="col-span-full grid grid-cols-subgrid text-sm text-muted-foreground">
            {sortable && <span />}
            <span>{keyLabel}</span>
            <span>{valueLabel}</span>
        </div>
    );
    const grid = cn('grid gap-2', sortable ? 'grid-cols-[auto_1fr_1fr_auto]' : 'grid-cols-[1fr_1fr_auto]');
    const ids = rows.map((row) => String(row.id));
    let table: ReactNode = null;
    if (rows.length > 0) {
        table = sortable ? (
            <SortableList
                keys={ids}
                onReorder={(order) => write(order.map((key) => rows[ids.indexOf(key)]))}
                className={grid}
            >
                {(order) => (
                    <>
                        {heading}
                        {order.map((key) => line(rows[ids.indexOf(key)], ids.indexOf(key)))}
                    </>
                )}
            </SortableList>
        ) : (
            <div className={grid}>
                {heading}
                {rows.map(line)}
            </div>
        );
    }

    return (
        <>
            <div
                ref={root}
                tabIndex={-1}
                role="group"
                aria-labelledby={`${id}-legend`}
                className="@container grid gap-2 outline-none"
            >
                {table}
                {!locked && !withoutAdding && (
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className="w-fit"
                        id={rows.length === 0 ? id : undefined}
                        data-item-add=""
                        onClick={add}
                    >
                        <PlusIcon aria-hidden="true" data-icon="inline-start" />
                        {t('forms.fields.key_value.add')}
                    </Button>
                )}
            </div>
            {sortable && <SortableInstructions id={instructions} />}
        </>
    );
}

function replace(rows: Row[], index: number, row: Row) {
    return rows.map((other, at) => (at === index ? row : other));
}

function toValue(rows: Row[], ordered: boolean) {
    return keyValueOf(
        rows.map((row) => [row.key, row.value]),
        ordered,
    );
}

function toRows(value: FormDataConvertible): Row[] {
    return keyValuePairs(value).map(([key, text]) => ({ id: (lastRow += 1), key, value: text, stored: true }));
}

// As the user edits them, until a value that they don't write, such as a reset one, replaces them.
function useRows(value: FormDataConvertible, ordered: boolean) {
    const [rows, setRows] = useState(() => toRows(value));
    const [shown, setShown] = useState<FormDataConvertible>(() => toValue(rows, ordered));
    const current = keyValueOf(keyValuePairs(value), ordered);
    if (!sameJson(shown, current)) {
        setShown(current);
        setRows(toRows(value));
    }
    const update = (next: Row[]) => {
        setRows(next);
        setShown(toValue(next, ordered));
    };
    return [rows, update] as const;
}
