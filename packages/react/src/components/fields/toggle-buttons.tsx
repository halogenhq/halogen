import { cn } from 'cn';
import { FieldHeading } from '@/components/fields/field-label';
import { toKey } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { Color, FieldProps, ToggleButtons } from '@/types';

/** A chosen button's color: `primary` unless the field sets one for its option. */
const pressedColors: Record<Color, string> = {
    primary: 'data-pressed:border-primary data-pressed:bg-primary data-pressed:text-primary-foreground',
    gray: 'data-pressed:border-muted-foreground data-pressed:bg-muted-foreground data-pressed:text-background',
    success:
        'data-pressed:border-emerald-700 data-pressed:bg-emerald-700 data-pressed:text-white dark:data-pressed:border-emerald-500 dark:data-pressed:bg-emerald-500 dark:data-pressed:text-emerald-950',
    warning:
        'data-pressed:border-amber-400 data-pressed:bg-amber-400 data-pressed:text-amber-950 dark:data-pressed:border-amber-400 dark:data-pressed:bg-amber-400',
    danger: 'data-pressed:border-destructive data-pressed:bg-destructive data-pressed:text-white',
    info: 'data-pressed:border-sky-700 data-pressed:bg-sky-700 data-pressed:text-white dark:data-pressed:border-sky-500 dark:data-pressed:bg-sky-500 dark:data-pressed:text-sky-950',
};

/**
 * Buttons under the field's label, one per option, with its icon and, while chosen, its color; joined into one control
 * when `grouped`. The value is the chosen option's, a boolean for a `boolean` field, or `null`, which only a nullable
 * column takes back by pressing the chosen button again. With `multiple`, it is the list of the chosen options'
 * values. A `boolean` field without options offers `true` and `false` in the locale's words.
 */
export function ToggleButtonsField(props: FieldProps<ToggleButtons>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { helperText, boolean, multiple, nullable, grouped } = component;
    const t = useTranslator();
    const options =
        component.options ??
        (boolean
            ? [
                  { value: 'true', label: t('values.true') },
                  { value: 'false', label: t('values.false') },
              ]
            : []);
    const colors = component.colors ?? {};
    const icons = component.icons ?? {};
    const chosen = toKey(value);
    const pressed = multiple ? (Array.isArray(value) ? value.map(String) : []) : chosen === null ? [] : [chosen];

    const choose = (next: string[]) => {
        if (multiple) return onChange(next);
        const option = next.find((candidate) => candidate !== chosen) ?? next[0];
        if (option === undefined) return nullable ? onChange(null) : undefined;
        onChange(boolean ? option === 'true' : option);
    };

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <ToggleGroup
                id={id}
                multiple={!!multiple}
                value={pressed}
                onValueChange={choose}
                onBlur={onBlur}
                disabled={disabled}
                variant="outline"
                spacing={grouped ? 0 : 2}
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className="flex-wrap"
            >
                {options.map((option) => {
                    const icon = icons[option.value];
                    return (
                        <ToggleGroupItem
                            key={option.value}
                            value={option.value}
                            aria-invalid={!!error}
                            className={cn(pressedColors[colors[option.value] ?? 'primary'])}
                        >
                            {icon && <Icon name={icon} aria-hidden="true" data-icon="inline-start" />}
                            {option.label}
                        </ToggleGroupItem>
                    );
                })}
            </ToggleGroup>
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
