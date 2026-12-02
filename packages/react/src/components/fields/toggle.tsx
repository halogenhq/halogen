import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { descriptionId, errorId } from '@/lib/form-store';
import type { FieldProps, Toggle } from '@/types';

/** A switch with its label inline, beside it, and the label of its current state, if it has one. */
export function ToggleField(props: FieldProps<Toggle>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, label, helperText, onLabel, offLabel } = component;
    const on = value === true;
    const stateId = onLabel || offLabel ? `${id}-state` : undefined;

    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            <Switch
                id={id}
                name={name}
                checked={on}
                onCheckedChange={(checked) => onChange(checked)}
                onBlur={onBlur}
                disabled={disabled}
                aria-invalid={!!error}
                aria-describedby={[stateId, ariaDescribedBy].filter(Boolean).join(' ') || undefined}
            />
            <FieldContent>
                <FieldLabel htmlFor={id}>{label}</FieldLabel>
                {stateId && (
                    <span id={stateId} aria-live="polite" className="text-sm text-muted-foreground">
                        {on ? onLabel : offLabel}
                    </span>
                )}
                {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
                <FieldError id={errorId(id)}>{error}</FieldError>
            </FieldContent>
        </Field>
    );
}
