import { colorClass, isBlankText, type Color, type TextInputColumn } from '@halogenhq/core';
import { numberInputText, readNumber, steppedText } from '@halogenhq/core/number-input';
import { focusCellBeside } from '@halogenhq/core/table';
import { isComposing } from '@ui-sdk/core';
import { useState, type KeyboardEvent } from 'react';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Icon } from '@/components/icon';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
import { useNavigation } from '@/hooks/use-row-navigation';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';

function textOf(value: unknown) {
    return value === null || value === undefined ? '' : String(value);
}

// A number input reads what is typed in the page's formatting locale and steps with the arrows, as a form's does.
// Enter goes to the same column of the next row, and with Shift of the one before it. The input saves as it is left.
export function TextInputColumnCell({ column, value, write }: ColumnCellProps<TextInputColumn>) {
    const { error, save, disabled } = useCellWrite(write);
    useNavigation('cells', !disabled);
    const locale = useFormattingLocale();
    const isNumber = column.type === 'number';
    const shown = isNumber ? numberInputText(value, locale) : textOf(value);
    const [draft, setDraft] = useState(shown);
    // The record's value as the draft started from it, so that a save that lands, or a rollback, restarts the draft.
    const [from, setFrom] = useState(shown);
    if (from !== shown) {
        setFrom(shown);
        setDraft(shown);
    }
    const number = isNumber ? readNumber(draft, locale) : null;
    const commit = () => {
        if (draft === shown) return;
        const blank = isBlankText(draft);
        save(blank && column.nullable === true ? null : isNumber && !blank ? number : draft);
    };
    const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
        if (isComposing(event)) return;
        if (event.key === 'Enter' && !focusCellBeside(event.currentTarget, event.shiftKey ? -1 : 1)) commit();
        if (event.key === 'Escape') setDraft(shown);
        const stepped = isNumber ? steppedText(draft, event, locale, column.step ?? 1) : null;
        if (stepped === null) return;
        event.preventDefault();
        setDraft(stepped);
    };
    const color = (icon: Color | null | undefined) => icon && colorClass(icon, 'solidText');

    return (
        <CellControl error={error} fills>
            <InputGroup aria-disabled={disabled || undefined} className="h-7 min-w-32">
                <InputGroupInput
                    type={isNumber ? 'text' : (column.type ?? 'text')}
                    role={isNumber ? 'spinbutton' : undefined}
                    inputMode={column.inputMode ?? (isNumber ? 'decimal' : undefined)}
                    aria-valuenow={typeof number === 'number' ? number : undefined}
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
