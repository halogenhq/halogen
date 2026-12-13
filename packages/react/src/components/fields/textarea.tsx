import { errorId, textValue, type FieldProps, type Textarea } from '@halogenhq/core';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { Textarea as TextareaControl } from '@/components/ui/textarea';
import { cn } from '@/lib/cn';

/**
 * A textarea that shows `rows` lines, and with `autosize`, grows with its text from there. With `cols` it is that many
 * characters wide rather than as wide as its column, and with `disableGrammarly` it asks Grammarly's extension, by the
 * attributes that the extension reads, to leave it alone.
 */
export function TextareaField(props: FieldProps<Textarea>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, maxLength, minLength, autosize, readOnly, cols, disableGrammarly } = component;
    const grammarly = disableGrammarly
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
                // `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`.
                style={autosize ? { minHeight: `calc(${rows}lh + 1rem + 2px)` } : undefined}
                className={cn(
                    autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed',
                    cols && 'w-auto max-w-full',
                    controlState({ readOnly, disabled }),
                )}
            />
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
