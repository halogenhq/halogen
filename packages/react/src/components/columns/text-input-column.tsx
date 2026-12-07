import type { Color, JsonValue, TextInputColumn } from '@halogenhq/core';
import { cn } from 'cn';
import { useState, type KeyboardEvent } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Icon } from '@/components/icon';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';

/** The color of an affix's icon. */
const iconColors: Record<Color, string> = {
    primary: 'text-primary',
    gray: 'text-gray',
    success: 'text-success',
    warning: 'text-warning',
    danger: 'text-danger',
    info: 'text-info',
};

/** The text an input shows for the record's value: a dash's empty input for none. */
function textOf(value: unknown) {
    return value === null || value === undefined ? '' : String(value);
}

/**
 * An input named by the column's header, which writes the record's column as it is left or Enter is pressed, when its
 * text changed; Escape puts the record's value back. A number input writes a number, and an empty input `null` on a
 * nullable column.
 */
export function TextInputColumnCell({ column, value, write }: ColumnCellProps<TextInputColumn>) {
    const { error, save, disabled } = useCellWrite(write);
    const shown = textOf(value);
    const [draft, setDraft] = useState(shown);
    // The record's value as the draft started from it, so that a save that lands, or a rollback, restarts the draft.
    const [from, setFrom] = useState(shown);
    if (from !== shown) {
        setFrom(shown);
        setDraft(shown);
    }
    const number = column.type === 'number';
    const commit = () => {
        if (draft === shown) return;
        const blank = draft.trim() === '';
        const next: JsonValue = blank && column.nullable === true ? null : number && !blank ? Number(draft) : draft;
        save(next);
    };
    const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
        if (event.key === 'Enter') commit();
        if (event.key === 'Escape') setDraft(shown);
    };
    const color = (icon: Color | null | undefined) => icon && iconColors[icon];

    return (
        <CellControl error={error}>
            <InputGroup aria-disabled={disabled || undefined} className="h-(--control-h-sm) min-w-32">
                <InputGroupInput
                    type={column.type ?? 'text'}
                    inputMode={column.inputMode ?? undefined}
                    step={number ? (column.step ?? 'any') : undefined}
                    placeholder={column.placeholder ?? undefined}
                    value={draft}
                    disabled={disabled}
                    aria-label={column.label}
                    aria-invalid={!!error}
                    onChange={(event) => setDraft(event.target.value)}
                    onBlur={commit}
                    onKeyDown={onKeyDown}
                />
                {(column.prefix || column.prefixIcon) && (
                    <InputGroupAddon align="inline-start">
                        {column.prefix && <InputGroupText>{column.prefix}</InputGroupText>}
                        {column.prefixIcon && (
                            <Icon
                                name={column.prefixIcon}
                                aria-hidden="true"
                                className={cn(color(column.prefixIconColor))}
                            />
                        )}
                    </InputGroupAddon>
                )}
                {(column.suffix || column.suffixIcon) && (
                    <InputGroupAddon align="inline-end">
                        {column.suffixIcon && (
                            <Icon
                                name={column.suffixIcon}
                                aria-hidden="true"
                                className={cn(color(column.suffixIconColor))}
                            />
                        )}
                        {column.suffix && <InputGroupText>{column.suffix}</InputGroupText>}
                    </InputGroupAddon>
                )}
            </InputGroup>
        </CellControl>
    );
}
