import { errorId, textValue, type FieldProps, type OneTimeCodeInput } from '@halogenhq/core';
import { OTPInput, OTPInputGroup, OTPInputSlot } from '@ui-sdk/react/otp-input';
import { useEffect, useRef } from 'react';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';

/**
 * A one-time code of digits, one slot each, on UI SDK's OTP input: one native input under the slots, which takes a
 * typed, pasted or autofilled code whole and asks phones and password managers for a code they received. With
 * `submitOnCompletion` the form submits once the last digit is in, after the store holds the whole code.
 *
 * The slots take the look of shadcn's `input-otp`. Its registry file isn't in `components/ui`, because adding it to
 * the set that `ui:check` compares flips the CLI's `"use client"` on the files after it.
 */
export function OneTimeCodeInputField(props: FieldProps<OneTimeCodeInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, readOnly, length, submitOnCompletion } = component;
    const code = value == null ? '' : String(value);
    const completed = useRef(false);

    useEffect(() => {
        if (!completed.current || code.length !== length) return;
        completed.current = false;
        (document.getElementById(id) as HTMLInputElement | null)?.form?.requestSubmit();
    }, [code, id, length]);

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <OTPInput
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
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
                className="flex w-fit items-center gap-2 data-disabled:cursor-not-allowed"
            >
                <OTPInputGroup className="flex items-center rounded-lg has-aria-invalid:border-destructive has-aria-invalid:ring-3 has-aria-invalid:ring-destructive/20 dark:has-aria-invalid:ring-destructive/40">
                    {Array.from({ length }, (_, index) => (
                        <OTPInputSlot
                            key={index}
                            index={index}
                            aria-invalid={!!error || undefined}
                            className={cn(
                                'relative flex size-8 items-center justify-center border-y border-e border-input text-sm transition-all outline-none first:rounded-s-lg first:border-s last:rounded-e-lg aria-invalid:border-destructive data-active:z-raised data-active:border-ring data-active:ring-3 data-active:ring-ring/50 data-active:aria-invalid:border-destructive data-active:aria-invalid:ring-destructive/20 dark:bg-input/30 dark:data-active:aria-invalid:ring-destructive/40',
                                controlState({ readOnly, disabled }),
                            )}
                        >
                            {(slot) => (
                                <>
                                    {slot.char}
                                    {slot.hasFakeCaret && (
                                        <span className="pointer-events-none absolute inset-0 flex items-center justify-center">
                                            <span className="h-4 w-px animate-caret-blink bg-foreground" />
                                        </span>
                                    )}
                                </>
                            )}
                        </OTPInputSlot>
                    ))}
                </OTPInputGroup>
            </OTPInput>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
