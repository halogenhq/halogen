import type { ChangeEvent } from 'react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
import { descriptionId, errorId, textValue } from '@/lib/form-store';
import type { FieldProps, TextInput } from '@/types';

export function TextInputField(props: FieldProps<TextInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, required, placeholder, helperText, maxLength, minLength, pattern, inputMode } = component;
    const { prefix, suffix } = component;
    const input = {
        id,
        name,
        type: component.type ?? 'text',
        required,
        disabled,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        inputMode: inputMode ?? undefined,
        value: value == null ? '' : String(value),
        onChange: (event: ChangeEvent<HTMLInputElement>) => onChange(textValue(component, event.target.value)),
        onBlur,
        autoComplete: component.type === 'password' ? 'new-password' : undefined,
        'aria-invalid': !!error,
        'aria-describedby': ariaDescribedBy,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            {prefix || suffix ? (
                <InputGroup>
                    <InputGroupInput {...input} />
                    {prefix && (
                        <InputGroupAddon align="inline-start">
                            <InputGroupText>{prefix}</InputGroupText>
                        </InputGroupAddon>
                    )}
                    {suffix && (
                        <InputGroupAddon align="inline-end">
                            <InputGroupText>{suffix}</InputGroupText>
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
