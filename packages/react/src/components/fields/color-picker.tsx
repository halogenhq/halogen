import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { ColorPicker, FieldProps } from '@/types';

/** A hex color, as the server's `hex_color` rule checks it. */
const HEX = '#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})';

/**
 * A text input of the color's hex, such as `#f59e0b`, beside a swatch that opens the browser's color picker. The swatch
 * picks an opaque color as `#rrggbb`, and shows a color typed with 3, 4 or 8 digits without its transparency. An empty
 * input writes `null` on a nullable column.
 */
export function ColorPickerField(props: FieldProps<ColorPicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, helperText, readOnly, nullable } = component;
    const t = useTranslator();
    const text = typeof value === 'string' ? value : '';
    const write = (next: string) => onChange(nullable && next === '' ? null : next);

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <InputGroup aria-disabled={disabled || undefined}>
                <InputGroupAddon align="inline-start">
                    {/* 24px, the smallest target WCAG 2.2 allows (2.5.8). */}
                    <input
                        type="color"
                        value={swatch(text)}
                        disabled={disabled || !!readOnly}
                        onChange={(event) => write(event.target.value)}
                        onBlur={onBlur}
                        aria-label={t('forms.fields.color.pick')}
                        aria-controls={id}
                        className="size-6 cursor-pointer rounded-sm border-0 bg-transparent p-0 disabled:cursor-not-allowed [&::-moz-color-swatch]:rounded-sm [&::-moz-color-swatch]:border-0 [&::-webkit-color-swatch]:rounded-sm [&::-webkit-color-swatch]:border-0 [&::-webkit-color-swatch-wrapper]:p-0"
                    />
                </InputGroupAddon>
                <InputGroupInput
                    id={id}
                    name={name}
                    value={text}
                    required={required}
                    disabled={disabled}
                    readOnly={readOnly ?? undefined}
                    placeholder={placeholder ?? '#000000'}
                    pattern={HEX}
                    spellCheck={false}
                    autoComplete="off"
                    className="font-mono"
                    onChange={(event) => write(event.target.value)}
                    onBlur={onBlur}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
            </InputGroup>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** The `#rrggbb` that the browser's color input shows for `text`: its color without transparency, or black. */
function swatch(text: string) {
    const digits = new RegExp(`^${HEX}$`).test(text) ? text.slice(1) : '000000';
    const rgb =
        digits.length <= 4 ? Array.from(digits.slice(0, 3), (digit) => digit + digit).join('') : digits.slice(0, 6);
    return `#${rgb.toLowerCase()}`;
}
