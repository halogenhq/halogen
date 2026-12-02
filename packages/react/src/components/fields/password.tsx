import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ChangeEvent } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { descriptionId, errorId } from '@/lib/form-store';
import type { FieldProps, Password } from '@/types';

/**
 * A masked input that always starts empty: the record never sends its hash. With `revealable`, a button shows and
 * hides what the user typed. The value is the plaintext as typed; the server leaves a blank password out, so an
 * edit keeps the current one.
 */
export function PasswordField(props: FieldProps<Password>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, placeholder, helperText, maxLength, minLength, pattern, revealable } = component;
    const [revealed, setRevealed] = useState(false);
    const input = {
        id,
        name,
        type: revealed ? 'text' : 'password',
        required,
        disabled,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        value: typeof value === 'string' ? value : '',
        onChange: (event: ChangeEvent<HTMLInputElement>) => onChange(event.target.value),
        onBlur,
        autoComplete: 'new-password',
        'aria-invalid': !!error,
        'aria-describedby': ariaDescribedBy,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {revealable ? (
                <InputGroup>
                    <InputGroupInput {...input} />
                    <InputGroupAddon align="inline-end">
                        <InputGroupButton
                            size="icon-xs"
                            aria-label={revealed ? 'Hide password' : 'Show password'}
                            aria-controls={id}
                            aria-pressed={revealed}
                            disabled={disabled}
                            onClick={() => setRevealed((shown) => !shown)}
                        >
                            {revealed ? <EyeOffIcon /> : <EyeIcon />}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
            ) : (
                <Input {...input} />
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
