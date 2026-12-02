import type { FormDataConvertible } from '@inertiajs/core';
import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ChangeEvent } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
import { descriptionId, errorId, numberValue, textValue } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, TextInput } from '@/types';

/**
 * A single-line input of text, a number or a password. A number input writes a JSON number, or `null` when it is
 * empty, and keeps the text as typed, such as `1.50`; an integer steps by 1 unless the field sets a step, and a
 * decimal takes any value without one. A password always starts empty, since the record never sends it, and with
 * `revealable` a button shows and hides what the user typed.
 */
export function TextInputField(props: FieldProps<TextInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, placeholder, helperText, maxLength, minLength, pattern, inputMode } = component;
    const { prefix, suffix, minValue, maxValue, step } = component;
    const isNumber = component.type === 'number';
    const isPassword = component.type === 'password';
    const revealable = isPassword && !!component.revealable;
    const [revealed, setRevealed] = useState(false);
    const t = useTranslator();
    const [numberText, setNumberText] = useNumberText(value);

    const input = {
        id,
        name,
        type: isPassword && revealed ? 'text' : (component.type ?? 'text'),
        required,
        disabled,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        inputMode: inputMode ?? undefined,
        min: minValue,
        max: maxValue,
        step: isNumber ? (step ?? (inputMode === 'numeric' ? 1 : 'any')) : undefined,
        value: isNumber ? numberText : isPassword ? (typeof value === 'string' ? value : '') : textOf(value),
        onChange: (event: ChangeEvent<HTMLInputElement>) => {
            const text = event.target.value;
            if (!isNumber) return onChange(textValue(component, text));
            const next = numberValue(text);
            setNumberText(text, next);
            onChange(next);
        },
        onBlur,
        autoComplete: isPassword ? 'new-password' : undefined,
        'aria-invalid': !!error,
        'aria-describedby': ariaDescribedBy,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {prefix || suffix || revealable ? (
                // A disabled group is inactive as a whole, its prefix and suffix included.
                <InputGroup aria-disabled={disabled || undefined}>
                    <InputGroupInput {...input} />
                    {prefix && (
                        <InputGroupAddon align="inline-start">
                            <InputGroupText>{prefix}</InputGroupText>
                        </InputGroupAddon>
                    )}
                    {(suffix || revealable) && (
                        <InputGroupAddon align="inline-end">
                            {suffix && <InputGroupText>{suffix}</InputGroupText>}
                            {revealable && (
                                <InputGroupButton
                                    size="icon-xs"
                                    aria-label={t(
                                        revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show',
                                    )}
                                    aria-controls={id}
                                    aria-pressed={revealed}
                                    disabled={disabled}
                                    onClick={() => setRevealed((shown) => !shown)}
                                >
                                    {revealed ? <EyeOffIcon /> : <EyeIcon />}
                                </InputGroupButton>
                            )}
                        </InputGroupAddon>
                    )}
                </InputGroup>
            ) : (
                <Input {...input} />
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

function textOf(value: FormDataConvertible) {
    return value == null ? '' : String(value);
}

/**
 * The text a number input shows: as the user typed it, until a value that the input didn't write, such as a reset
 * one, replaces it.
 */
function useNumberText(value: FormDataConvertible) {
    const [text, setText] = useState(() => textOf(value));
    const [shown, setShown] = useState(value);
    if (shown !== value) {
        setShown(value);
        setText(textOf(value));
    }
    const write = (next: string, written: FormDataConvertible) => {
        setText(next);
        setShown(written);
    };
    return [text, write] as const;
}
