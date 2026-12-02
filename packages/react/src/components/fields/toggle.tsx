import { cn } from 'cn';
import { Icon } from '@/components/icon';
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldContent, FieldDescription, FieldError } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { descriptionId, errorId } from '@/lib/form-store';
import type { Color, FieldProps, Toggle } from '@/types';

/** The track's color while the switch is on: `primary` unless the field sets one. */
const onColors: Record<Color, string> = {
    primary: 'data-checked:bg-primary',
    gray: 'data-checked:bg-muted-foreground',
    success: 'data-checked:bg-emerald-600 dark:data-checked:bg-emerald-500',
    warning: 'data-checked:bg-amber-500 dark:data-checked:bg-amber-400',
    danger: 'data-checked:bg-destructive',
    info: 'data-checked:bg-sky-600 dark:data-checked:bg-sky-500',
};

/** The track's color while the switch is off: `gray` unless the field sets one. */
const offColors: Record<Color, string> = {
    primary: 'data-unchecked:bg-primary dark:data-unchecked:bg-primary',
    gray: 'data-unchecked:bg-input dark:data-unchecked:bg-input/80',
    success: 'data-unchecked:bg-emerald-600 dark:data-unchecked:bg-emerald-500',
    warning: 'data-unchecked:bg-amber-500 dark:data-unchecked:bg-amber-400',
    danger: 'data-unchecked:bg-destructive dark:data-unchecked:bg-destructive',
    info: 'data-unchecked:bg-sky-600 dark:data-unchecked:bg-sky-500',
};

/** The icon's color in the thumb, which matches the track. */
const iconColors: Record<Color, string> = {
    primary: 'text-primary',
    gray: 'text-muted-foreground',
    success: 'text-emerald-600 dark:text-emerald-500',
    warning: 'text-amber-500 dark:text-amber-400',
    danger: 'text-destructive',
    info: 'text-sky-600 dark:text-sky-500',
};

/**
 * A switch with its label beside it, or above it when `inline` is `false`. The thumb shows `onIcon` or `offIcon`
 * for the current state, and the track takes `onColor` or `offColor`.
 */
export function ToggleField(props: FieldProps<Toggle>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, helperText, onIcon, offIcon } = component;
    const onColor = component.onColor ?? 'primary';
    const offColor = component.offColor ?? 'gray';
    const inline = component.inline ?? true;
    const on = value === true;
    const icon = on ? onIcon : offIcon;

    const control = (
        <span className="relative inline-flex w-fit shrink-0">
            <Switch
                id={id}
                name={name}
                checked={on}
                onCheckedChange={(checked) => onChange(checked)}
                onBlur={onBlur}
                disabled={disabled}
                className={cn(onColors[onColor], offColors[offColor])}
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
            />
            {icon && (
                <span
                    aria-hidden="true"
                    data-slot="toggle-icon"
                    className={cn(
                        'pointer-events-none absolute top-1/2 flex size-2.5 -translate-y-1/2 overflow-hidden [&>svg]:size-full',
                        on ? 'right-1' : 'left-1',
                        iconColors[on ? onColor : offColor],
                    )}
                >
                    <Icon name={icon} />
                </span>
            )}
        </span>
    );
    const description = (
        <>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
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
