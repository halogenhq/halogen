import { colorClass, isBlankText, type Color, type TextInputColumn } from '@halogenhq/core';
import { readNumber } from '@halogenhq/core/number-input';
import { isComposing } from '@ui-sdk/core';
import { useState, type KeyboardEvent } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Icon } from '@/components/icon';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';

function textOf(value: unknown) {
    return value === null || value === undefined ? '' : String(value);
}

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
        const blank = isBlankText(draft);
        const next = blank && column.nullable === true ? null : number && !blank ? readNumber(draft) : draft;
        save(next);
    };
    const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
        if (isComposing(event)) return;
        if (event.key === 'Enter') commit();
        if (event.key === 'Escape') setDraft(shown);
    };
    const color = (icon: Color | null | undefined) => icon && colorClass(icon, 'solidText');

    return (
        <CellControl error={error} fills>
            <InputGroup aria-disabled={disabled || undefined} className="h-7 min-w-32">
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
                        {column.prefix && (
                            <InputGroupText>
                                <bdi>{column.prefix}</bdi>
                            </InputGroupText>
                        )}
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
                        {column.suffix && (
                            <InputGroupText>
                                <bdi>{column.suffix}</bdi>
                            </InputGroupText>
                        )}
                    </InputGroupAddon>
                )}
            </InputGroup>
        </CellControl>
    );
}
