import { errorId, type FieldProps, type Slider } from '@halogenhq/core';
import {
    Slider as SliderRoot,
    SliderControl,
    SliderIndicator,
    SliderThumb,
    SliderTrack,
    SliderValue,
} from '@ui-sdk/react/slider';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

// A nullable column's empty value shows the thumbs at the ends until one moves. It composes UI SDK's slider parts in
// the registry slider's look, since each thumb's range input needs a name of its own and the label sits above the
// track.
export function SliderField(props: FieldProps<Slider>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { label, minValue, maxValue, step, range } = component;
    const t = useTranslator();
    const shown = range
        ? Array.isArray(value) && value.length === 2
            ? value.map(Number)
            : [minValue, maxValue]
        : typeof value === 'number'
          ? value
          : minValue;
    const thumbs = range
        ? [t('forms.fields.slider.low', { label }), t('forms.fields.slider.high', { label })]
        : [label];

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            <SliderRoot
                id={id}
                value={shown}
                onValueChange={(next) => onChange(next)}
                onValueCommit={() => onBlur?.()}
                min={minValue}
                max={maxValue}
                step={step ?? undefined}
                required={component.required}
                disabled={disabled}
                readOnly={component.readOnly ?? undefined}
                thumbAlignment="edge"
                className="flex w-full flex-col gap-3"
            >
                <div className="flex items-center justify-between gap-2">
                    <FieldHeading component={component} id={id} />
                    <SliderValue className="text-sm text-muted-foreground tabular-nums" />
                </div>
                <SliderControl className="relative flex w-full touch-none items-center py-2 select-none data-disabled:opacity-50">
                    <SliderTrack className="relative h-1 w-full grow overflow-hidden rounded-full bg-muted select-none">
                        <SliderIndicator className="h-full bg-primary select-none" />
                    </SliderTrack>
                    {thumbs.map((name, index) => (
                        <SliderThumb
                            key={index}
                            index={index}
                            aria-label={name}
                            aria-describedby={ariaDescribedBy}
                            data-invalid={error ? '' : undefined}
                            className="relative block size-3 shrink-0 rounded-full border border-ring bg-white ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 data-disabled:pointer-events-none data-invalid:border-destructive data-invalid:focus-visible:ring-ring pointer-coarse:after:-inset-4"
                        />
                    ))}
                </SliderControl>
            </SliderRoot>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
