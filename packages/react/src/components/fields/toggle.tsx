import { colorClass, errorId, type FieldProps, type Toggle } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { Icon } from '@/components/icon';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldContent, FieldError } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/cn';

type SwitchLook = Pick<Toggle, 'onIcon' | 'offIcon' | 'onColor' | 'offColor'>;

// A switch whose thumb shows `onIcon` or `offIcon` for the current state, and whose track takes `onColor` or
// `offColor`, `primary` and `gray` unless the look sets them. A toggle field and a toggle column share it.
export function ToggleSwitch({
    onIcon,
    offIcon,
    onColor,
    offColor,
    checked,
    className,
    ...props
}: SwitchLook & ComponentProps<typeof Switch>) {
    const on = checked === true;
    const icon = on ? onIcon : offIcon;
    const onTrack = onColor ?? 'primary';
    const offTrack = offColor ?? 'gray';
    return (
        <span className="relative inline-flex w-fit shrink-0">
            <Switch
                checked={on}
                // One colour at a time, since each binds the one tone that the track reads.
                className={cn(on ? colorClass(onTrack, 'checked') : colorClass(offTrack, 'unchecked'), className)}
                {...props}
            />
            {icon && (
                <span
                    aria-hidden="true"
                    data-slot="toggle-icon"
                    className={cn(
                        'pointer-events-none absolute top-1/2 flex size-2.5 -translate-y-1/2 overflow-hidden [&>svg]:size-full',
                        on ? 'end-1' : 'start-1',
                        colorClass(on ? onTrack : offTrack, 'solidText'),
                    )}
                >
                    <Icon name={icon} />
                </span>
            )}
        </span>
    );
}

// A switch with its label beside it, or above it when `inline` is `false`. The thumb shows `onIcon` or `offIcon` for
// the current state, and the track takes `onColor` or `offColor`.
export function ToggleField(props: FieldProps<Toggle>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, onIcon, offIcon, onColor, offColor } = component;
    const inline = component.inline ?? true;

    const control = (
        <ToggleSwitch
            id={id}
            name={name}
            checked={value === true}
            onCheckedChange={(checked) => onChange(checked)}
            required={component.accepted}
            onBlur={onBlur}
            disabled={disabled}
            onIcon={onIcon}
            offIcon={offIcon}
            onColor={onColor}
            offColor={offColor}
            aria-invalid={!!error}
            aria-describedby={ariaDescribedBy}
        />
    );
    const description = (
        <>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </>
    );

    if (!inline) {
        return (
            <Field data-invalid={!!error}>
                <FieldHeading component={component} id={id} />
                {control}
                {description}
            </Field>
        );
    }
    return (
        <Field orientation="horizontal" data-invalid={!!error}>
            {control}
            <FieldContent>
                <FieldHeading component={component} id={id} />
                {description}
            </FieldContent>
        </Field>
    );
}
