import { errorId, type ColorFormat, type ColorPicker, type FieldProps } from '@halogenhq/core';
import { parseColor } from '@ui-sdk/react/color';
import {
    ColorPickerArea,
    ColorPickerAreaCanvas,
    ColorPickerAreaThumb,
    ColorPicker as ColorPickerRoot,
    ColorPickerSlider,
    ColorPickerSliderThumb,
    ColorPickerSwatch,
    ColorPickerSwatches,
    ColorPickerSwatchItem,
} from '@ui-sdk/react/color-picker';
import { XIcon } from 'lucide-react';
import { useState } from 'react';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** A hex color, as the server's `hex_color` rule checks it. */
const HEX = '#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})';

/** The space whose channels the picker edits for each format, which writes the value in that format. */
const SPACES = { hex: 'hsv', rgb: 'srgb', hsl: 'hsl', oklch: 'oklch' } as const satisfies Record<ColorFormat, string>;

/** The color the picker's parts start from while the input holds none. */
const START = { hex: '#808080', rgb: 'rgb(128 128 128)', hsl: 'hsl(0 0% 50%)', oklch: 'oklch(0.6 0 0)' };

/**
 * A text input of the color in its format, hex by default, such as `#f59e0b`, beside a swatch that opens UI SDK's
 * color picker: an area, a hue slider, a transparency slider with `alpha`, and the field's swatches. The input is
 * the field's own, so it may stay empty: an empty color shows a crossed swatch, writes `null` on a nullable column,
 * and a button clears a color that the column may lose.
 */
export function ColorPickerField(props: FieldProps<ColorPicker>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, readOnly, nullable, alpha, swatches } = component;
    const format = component.format ?? 'hex';
    const t = useTranslator();
    const text = typeof value === 'string' ? value : '';
    const color = parseColor(text) ? text : null;
    const write = (next: string) => onChange(nullable && next === '' ? null : next);
    // The picker opens under the whole field, not under the swatch inside it.
    const [group, setGroup] = useState<HTMLDivElement | null>(null);

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <InputGroup
                ref={setGroup}
                aria-disabled={disabled || undefined}
                className={cn('h-control', controlState({ readOnly, disabled }))}
            >
                <InputGroupAddon align="inline-start">
                    <ColorPickerRoot
                        value={color ?? START[format]}
                        onValueChange={(next) => write(next)}
                        space={SPACES[format]}
                        disabled={disabled}
                        readOnly={readOnly ?? undefined}
                        aria-label={component.label}
                    >
                        <Popover>
                            {/* 24px, the smallest target WCAG 2.2 allows (2.5.8). */}
                            <PopoverTrigger
                                aria-label={t('forms.fields.color.pick')}
                                aria-controls={id}
                                disabled={disabled}
                                className="relative size-6 shrink-0 cursor-pointer overflow-hidden rounded-sm border border-border disabled:cursor-not-allowed"
                            >
                                {color ? (
                                    <ColorPickerSwatch className="absolute inset-0 bg-(--color-picker-color)" />
                                ) : (
                                    <span
                                        aria-hidden="true"
                                        title={t('forms.fields.color.empty')}
                                        className="absolute inset-0 swatch-none"
                                    />
                                )}
                            </PopoverTrigger>
                            <PopoverContent anchor={group} align="start" className="w-64">
                                <ColorPickerArea
                                    aria-label={t('forms.fields.color.area', { label: component.label })}
                                    className="relative h-36 w-full rounded-md bg-(image:--color-area-background)"
                                >
                                    {format === 'oklch' && <ColorPickerAreaCanvas className="absolute inset-0" />}
                                    <ColorPickerAreaThumb className="size-4 rounded-full border-2 border-white bg-(--color-picker-color) shadow-sm" />
                                </ColorPickerArea>
                                <ColorPickerSlider
                                    channel="hue"
                                    aria-label={t('forms.fields.color.hue')}
                                    className="relative h-3 w-full rounded-full bg-(image:--color-slider-background)"
                                >
                                    <ColorPickerSliderThumb className="size-4 rounded-full border-2 border-white bg-(--color-picker-color) shadow-sm" />
                                </ColorPickerSlider>
                                {alpha && (
                                    <ColorPickerSlider
                                        channel="alpha"
                                        aria-label={t('forms.fields.color.alpha')}
                                        className="relative h-3 w-full rounded-full alpha-track"
                                    >
                                        <ColorPickerSliderThumb className="size-4 rounded-full border-2 border-white bg-(--color-picker-color) shadow-sm" />
                                    </ColorPickerSlider>
                                )}
                                {!!swatches?.length && (
                                    <ColorPickerSwatches
                                        aria-label={t('forms.fields.color.swatches')}
                                        className="flex flex-wrap gap-1.5"
                                    >
                                        {swatches.map((swatch) => (
                                            <ColorPickerSwatchItem
                                                key={swatch}
                                                value={swatch}
                                                className="size-6 cursor-pointer rounded-sm border border-border bg-(--color-picker-color) data-[selected]:ring-2 data-[selected]:ring-ring"
                                            />
                                        ))}
                                    </ColorPickerSwatches>
                                )}
                            </PopoverContent>
                        </Popover>
                    </ColorPickerRoot>
                </InputGroupAddon>
                <InputGroupInput
                    id={id}
                    name={name}
                    value={text}
                    required={required}
                    disabled={disabled}
                    readOnly={readOnly ?? undefined}
                    placeholder={placeholder ?? START[format]}
                    pattern={format === 'hex' ? HEX : undefined}
                    spellCheck={false}
                    autoComplete="off"
                    className={cn('font-mono', groupControlState({ disabled }))}
                    onChange={(event) => write(event.target.value)}
                    onBlur={onBlur}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
                {nullable && text !== '' && !readOnly && (
                    <InputGroupAddon align="inline-end">
                        <InputGroupButton
                            size="icon-xs"
                            aria-label={t('forms.fields.color.clear')}
                            aria-controls={id}
                            disabled={disabled}
                            onClick={() => write('')}
                        >
                            <XIcon />
                        </InputGroupButton>
                    </InputGroupAddon>
                )}
            </InputGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
