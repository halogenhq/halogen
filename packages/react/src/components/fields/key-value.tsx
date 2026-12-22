import {
    errorId,
    isBlankText,
    keyValueOf,
    keyValuePairs,
    sameJson,
    type FieldProps,
    type KeyValue,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { ArrowDownIcon, ArrowUpIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { controlState, controlSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { useOfferBack } from '@/components/fields/item-list';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useItemFocus } from '@/hooks/use-item-focus';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// `stored` marks a pair that the value held, whose key `withoutEditingKeys` keeps. Its own `id` keeps the row's inputs
// and their focus as the rows before it go or move.
type Row = { id: number; key: string; value: string; stored?: boolean };

let lastRow = 0;

// The value holds the rows that have a key, a key once with its last row's value, as an object, or as a list in the
// rows' order where the field is `reorderable`. A row being typed keeps its place while its key is empty or repeats
// another.
export function KeyValueField(props: FieldProps<KeyValue>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { keyPlaceholder, valuePlaceholder, readOnly } = component;
    const { withoutAdding, withoutDeleting, withoutEditingKeys, withoutEditingValues } = component;
    const t = useTranslator();
    const keyLabel = component.keyLabel ?? t('forms.fields.key_value.key');
    const valueLabel = component.valueLabel ?? t('forms.fields.key_value.value');
    const ordered = !!component.reorderable;
    const [rows, setRows] = useRows(value, ordered);
    const locked = disabled || !!readOnly;
    const sortable = ordered && !locked;
    const buttons = sortable && !!component.reorderableWithButtons;
    const instructions = useId();

    const write = (next: Row[]) => {
        setRows(next);
        onChange(toValue(next, ordered));
    };
    const move = (index: number, to: number) => {
        const next = [...rows];
        next.splice(to, 0, ...next.splice(index, 1));
        write(next);
    };
    const { root, focusAdded, focusAfter } = useItemFocus(rows.map(({ id }) => `row-${id}`));
    const offerBack = useOfferBack<Row>((index, row) => {
        focusAdded(`row-${row.id}`);
        write([...rows.slice(0, index), row, ...rows.slice(index)]);
    });
    const add = () => {
        const row = { id: (lastRow += 1), key: '', value: '' };
        focusAdded(`row-${row.id}`);
        setRows([...rows, row]);
    };
    const remove = (index: number) => {
        focusAfter(index);
        write(rows.filter((_, other) => other !== index));
        offerBack(index, rows[index], nameOf(rows[index], index));
    };
    const nameOf = (row: Row, index: number) =>
        isBlankText(row.key) ? t('forms.fields.key_value.row', { position: index + 1 }) : row.key;

    const line = (row: Row, index: number) => {
        const keyLocked = !!readOnly || (!!withoutEditingKeys && !!row.stored);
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
                    className={cn('h-control', controlState({ readOnly: keyLocked, disabled }))}
                    onChange={(event) => write(replace(rows, index, { ...row, key: event.target.value }))}
                    onBlur={onBlur}
                    aria-label={`${keyLabel} ${index + 1}`}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
                <Input
                    value={row.value}
                    placeholder={valuePlaceholder ?? undefined}
                    disabled={disabled}
                    readOnly={!!readOnly || !!withoutEditingValues || undefined}
                    className={cn(
                        'h-control',
                        controlState({ readOnly: !!readOnly || !!withoutEditingValues, disabled }),
                    )}
                    onChange={(event) => write(replace(rows, index, { ...row, value: event.target.value }))}
                    onBlur={onBlur}
                    aria-label={`${valueLabel} ${index + 1}`}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
                <div
                    className={cn(
                        'flex items-center gap-1',
                        buttons && '@max-md:col-[2/-1] @max-md:row-start-2 @max-md:justify-self-end',
                    )}
                >
                    {buttons && (
                        <>
                            <MoveButton
                                label={t('forms.fields.key_value.move_up', { label: nameOf(row, index) })}
                                disabled={index === 0}
                                onClick={() => move(index, index - 1)}
                            >
                                <ArrowUpIcon aria-hidden="true" />
                            </MoveButton>
                            <MoveButton
                                label={t('forms.fields.key_value.move_down', { label: nameOf(row, index) })}
                                disabled={index === rows.length - 1}
                                onClick={() => move(index, index + 1)}
                            >
                                <ArrowDownIcon aria-hidden="true" />
                            </MoveButton>
                        </>
                    )}
                    {!locked && !withoutDeleting && (
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon"
                            className="size-control"
                            aria-label={`${t('forms.fields.key_value.remove')} ${index + 1}`}
                            onClick={() => remove(index)}
                        >
                            <Trash2Icon aria-hidden="true" />
                        </Button>
                    )}
                </div>
            </>
        );
        const className = 'col-span-full grid grid-cols-subgrid items-center';
        return sortable ? (
            <SortableItem key={row.id} value={String(row.id)} data-item={`row-${row.id}`} className={className}>
                {cells}
            </SortableItem>
        ) : (
            <div key={row.id} data-item={`row-${row.id}`} className={className}>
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
    const grid = cn(
        'grid gap-2',
        sortable ? 'grid-cols-key-value-sortable' : 'grid-cols-key-value',
        buttons && '@max-md:grid-cols-key-value-stacked',
    );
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
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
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
                        className={cn('h-control-sm w-fit', controlSurface)}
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
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

function MoveButton({
    label,
    disabled,
    onClick,
    children,
}: {
    label: string;
    disabled: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <Button type="button" variant="ghost" size="icon-sm" aria-label={label} disabled={disabled} onClick={onClick}>
            {children}
        </Button>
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
    const current = value ?? (ordered ? [] : {});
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
