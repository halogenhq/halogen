import { errorId, textValue, type FieldProps, type OneTimeCodeInput } from '@halogenhq/core';
import { useEffect, useRef } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';

// With `submitOnCompletion` the form submits after the store holds the whole code.
export function OneTimeCodeInputField(props: FieldProps<OneTimeCodeInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, readOnly, length, submitOnCompletion, autofocus } = component;
    const code = value == null ? '' : String(value);
    const completed = useRef(false);

    useEffect(() => {
        if (!completed.current || code.length !== length) return;
        completed.current = false;
        (document.getElementById(id) as HTMLInputElement | null)?.form?.requestSubmit();
    }, [code, id, length]);

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            <FieldHeading component={component} id={id} />
            <InputOTP
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
                autoFocus={autofocus ?? undefined}
                maxLength={length}
                pattern="digits"
                autoComplete="one-time-code"
                value={code}
                onValueChange={(next) => onChange(textValue(component, next))}
                onValueCommit={() => {
                    completed.current = !!submitOnCompletion;
                }}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                className="w-fit"
            >
                <InputOTPGroup>
                    {Array.from({ length }, (_, index) => (
                        <InputOTPSlot key={index} index={index} aria-invalid={!!error || undefined} />
                    ))}
                </InputOTPGroup>
            </InputOTP>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
