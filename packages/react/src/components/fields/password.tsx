import type { FormDataConvertible } from '@inertiajs/core';
import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import type { FieldProps, Password } from '@/types';

/**
 * A masked input that always starts empty: the record never sends its hash. With `revealable`, a button shows and
 * hides what the user typed.
 */
export function PasswordField({ component, error }: FieldProps<Password>) {
    const { name, label, required, placeholder, helperText, maxLength, minLength, pattern, revealable } = component;
    const [revealed, setRevealed] = useState(false);
    const props = {
        id: name,
        name,
        type: revealed ? 'text' : 'password',
        required,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        autoComplete: 'new-password',
        'aria-invalid': !!error,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            {revealable ? (
                <InputGroup>
                    <InputGroupInput {...props} />
                    <InputGroupAddon align="inline-end">
                        <InputGroupButton
                            size="icon-xs"
                            aria-label={revealed ? 'Hide password' : 'Show password'}
                            aria-controls={name}
                            aria-pressed={revealed}
                            onClick={() => setRevealed((shown) => !shown)}
                        >
                            {revealed ? <EyeOffIcon /> : <EyeIcon />}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
            ) : (
                <Input {...props} />
            )}
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** The plaintext as typed. The server leaves a blank password out, so an edit keeps the current one. */
export function transform(_component: Password, value: FormDataConvertible) {
    return value;
}
