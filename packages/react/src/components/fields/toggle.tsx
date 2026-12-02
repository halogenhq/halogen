import type { FormDataConvertible } from '@inertiajs/core';
import { useState } from 'react';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import type { FieldProps, Toggle } from '@/types';

/** A switch with its label inline, beside it, and the label of its current state, if it has one. */
export function ToggleField({ component, value, error }: FieldProps<Toggle>) {
    const { name, label, helperText, onLabel, offLabel } = component;
    const [on, setOn] = useState(value === true);
    const state = on ? onLabel : offLabel;

    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            <Switch
                id={name}
                name={name}
                checked={on}
                onCheckedChange={setOn}
                aria-invalid={!!error}
                aria-describedby={onLabel || offLabel ? `${name}-state` : undefined}
            />
            <FieldContent>
                <FieldLabel htmlFor={name}>{label}</FieldLabel>
                {(onLabel || offLabel) && (
                    <span id={`${name}-state`} aria-live="polite" className="text-sm text-muted-foreground">
                        {state}
                    </span>
                )}
                {helperText && <FieldDescription>{helperText}</FieldDescription>}
                <FieldError>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}

/** An off switch submits nothing, so the field always sends a boolean. */
export function transform(_component: Toggle, value: FormDataConvertible) {
    return value === 'on' || value === true;
}
