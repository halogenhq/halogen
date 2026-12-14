import { errorId, type FieldProps, type KeyValue } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { PlusIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';
import { controlState, controlSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import { FieldError, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * A pair as the field shows it: `stored` when the value held it, whose key `withoutEditingKeys: true` keeps, under an `id`
 * of its own, so that a row keeps its inputs and their focus as the rows before it go.
 */
type Row = { id: number; key: string; value: string; stored?: boolean };

let lastRow = 0;

/**
 * A row per pair, with an input for its key and one for its value and a button that deletes it, under headings that
 * name the two columns, and a button that adds an empty row. The value is the JSON object of the rows that have a
 * key, the last one winning when two share it. A row being typed keeps its place while its key is empty or repeats
 * another. The field's locks leave out the add and delete buttons, and keep the stored keys or every value as they
 * are.
 */
export function KeyValueField(props: FieldProps<KeyValue>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { keyPlaceholder, valuePlaceholder, readOnly } = component;
    const { withoutAdding, withoutDeleting, withoutEditingKeys, withoutEditingValues } = component;
    const t = useTranslator();
    const keyLabel = component.keyLabel ?? t('forms.fields.key_value.key');
    const valueLabel = component.valueLabel ?? t('forms.fields.key_value.value');
    const [rows, setRows] = useRows(value);
    const locked = disabled || !!readOnly;

    const write = (next: Row[]) => {
        setRows(next);
        onChange(toObject(next));
    };

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <div role="group" aria-labelledby={`${id}-legend`} className="grid gap-2">
                {rows.length > 0 && (
                    <div aria-hidden="true" className="grid grid-cols-key-value gap-2 text-sm text-muted-foreground">
                        <span>{keyLabel}</span>
                        <span>{valueLabel}</span>
                    </div>
                )}
                {rows.map((row, index) => (
                    <div key={row.id} className="grid grid-cols-key-value items-center gap-2">
                        <Input
                            id={index === 0 ? id : undefined}
                            value={row.key}
                            placeholder={keyPlaceholder ?? undefined}
                            disabled={disabled}
                            readOnly={!!readOnly || (!!withoutEditingKeys && !!row.stored) || undefined}
                            className={cn(
                                'h-control',
                                controlState({
                                    readOnly: !!readOnly || (!!withoutEditingKeys && !!row.stored),
                                    disabled,
                                }),
                            )}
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
                        {!locked && !withoutDeleting && (
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                className="size-control"
                                aria-label={`${t('forms.fields.key_value.remove')} ${index + 1}`}
                                onClick={() => write(rows.filter((_, other) => other !== index))}
                            >
                                <Trash2Icon aria-hidden="true" />
                            </Button>
                        )}
                    </div>
                ))}
                {!locked && !withoutAdding && (
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm w-fit', controlSurface)}
                        id={rows.length === 0 ? id : undefined}
                        onClick={() => setRows([...rows, { id: (lastRow += 1), key: '', value: '' }])}
                    >
                        <PlusIcon aria-hidden="true" data-icon="inline-start" />
                        {t('forms.fields.key_value.add')}
                    </Button>
                )}
            </div>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

function replace(rows: Row[], index: number, row: Row) {
    return rows.map((other, at) => (at === index ? row : other));
}

/** The pairs of the rows that have a key. */
function toObject(rows: Row[]): Record<string, string> {
    return Object.fromEntries(rows.filter((row) => row.key.trim() !== '').map((row) => [row.key, row.value]));
}

function toRows(value: FormDataConvertible): Row[] {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return [];
    return Object.entries(value).map(([key, text]) => ({
        id: (lastRow += 1),
        key,
        value: text == null ? '' : String(text),
        stored: true,
    }));
}

/**
 * The rows the field shows: as the user edits them, until a value that they don't write, such as a reset one,
 * replaces them.
 */
function useRows(value: FormDataConvertible) {
    const [rows, setRows] = useState(() => toRows(value));
    const [shown, setShown] = useState(() => JSON.stringify(toObject(rows)));
    const current = JSON.stringify(value ?? {});
    if (shown !== current) {
        setShown(current);
        setRows(toRows(value));
    }
    const update = (next: Row[]) => {
        setRows(next);
        setShown(JSON.stringify(toObject(next)));
    };
    return [rows, update] as const;
}
