import { errorId, textValue, type FieldProps, type Textarea } from '@halogenhq/core';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { Textarea as TextareaControl } from '@/components/ui/textarea';
import { cn } from '@/lib/cn';

// `withoutGrammarly` asks Grammarly's extension, by the attributes that it reads, to leave the field alone.
export function TextareaField(props: FieldProps<Textarea>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, maxLength, minLength, autosize, readOnly, cols, withoutGrammarly } = component;
    const grammarly = withoutGrammarly
        ? { 'data-gramm': 'false', 'data-gramm_editor': 'false', 'data-enable-grammarly': 'false' }
        : {};
    const rows = component.rows ?? 4;

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <TextareaControl
                id={id}
                name={name}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
                placeholder={placeholder ?? undefined}
                maxLength={maxLength ?? undefined}
                minLength={minLength ?? undefined}
                rows={rows}
                cols={cols ?? undefined}
                {...grammarly}
                value={value == null ? '' : String(value)}
                onChange={(event) => onChange(textValue(component, event.target.value))}
                onBlur={onBlur}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                // `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`. A field
                // stretches its control over its column, whatever its `cols`.
                style={{
                    ...(autosize && { minHeight: `calc(${rows}lh + 1rem + 2px)` }),
                    ...(cols && { width: `calc(${cols}ch + 1.25rem + 2px)` }),
                }}
                className={cn(
                    autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed',
                    cols && 'max-w-full',
                    controlState({ readOnly, disabled }),
                )}
            />
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
