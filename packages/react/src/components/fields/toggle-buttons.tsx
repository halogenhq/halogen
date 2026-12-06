import { errorId, type ActionSize, type Color, type FieldProps, type ToggleButtons } from '@halogenhq/core';
import { cn } from 'cn';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { choiceLayout, gridColumns } from '@/components/fields/grid';
import { toKey } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { FieldError, FieldSet } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';

/** A chosen button's color: `primary` unless the field sets one for its option. */
const pressedColors: Record<Color, string> = {
    primary: 'data-pressed:border-primary data-pressed:bg-primary data-pressed:text-primary-foreground',
    gray: 'data-pressed:border-gray data-pressed:bg-gray data-pressed:text-gray-foreground',
    success: 'data-pressed:border-success data-pressed:bg-success data-pressed:text-success-foreground',
    warning: 'data-pressed:border-warning data-pressed:bg-warning data-pressed:text-warning-foreground',
    danger: 'data-pressed:border-danger data-pressed:bg-danger data-pressed:text-danger-foreground',
    info: 'data-pressed:border-info data-pressed:bg-info data-pressed:text-info-foreground',
};

/** The toggle's size for each of an action's: the form's controls are `md`. */
const sizes: Record<ActionSize, 'sm' | 'default' | 'lg'> = { xs: 'sm', sm: 'sm', md: 'default', lg: 'lg' };

/**
 * Buttons under the field's label, one per option, with its icon, its tooltip and, while chosen, its color; joined
 * into one control when `grouped`, laid out in the field's `columns`, or stretched to its width when `fullWidth`. With
 * `hiddenButtonLabels`, a button shows its icon alone, and its label still names it for a screen reader. A disabled
 * option's button shows but can't be pressed. The value is the chosen option's, a boolean for a `boolean` field, or
 * `null`, which only a nullable column takes back by pressing the chosen button again. With `multiple`, it is the
 * list of the chosen options' values. A `boolean` field without options offers `true` and `false` in the locale's
 * words.
 */
export function ToggleButtonsField(props: FieldProps<ToggleButtons>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { boolean, multiple, nullable, grouped, columns, gridDirection, hiddenButtonLabels, fullWidth } = component;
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
    const tooltips = component.tooltips ?? {};
    const disabledOptions = component.disabledOptions ?? [];
    const chosen = toKey(value);
    const pressed = multiple ? (Array.isArray(value) ? value.map(String) : []) : chosen === null ? [] : [chosen];
    const layout = columns ? choiceLayout(gridColumns(columns), gridDirection) : null;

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
                size={sizes[component.size ?? 'md']}
                spacing={grouped ? 0 : 2}
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className={cn('flex-wrap', (fullWidth || layout) && 'w-full', layout?.className)}
                style={layout?.style}
            >
                {options.map((option) => {
                    const icon = icons[option.value];
                    const tooltip = tooltips[option.value];
                    const button = (
                        <ToggleGroupItem
                            key={option.value}
                            value={option.value}
                            disabled={disabledOptions.includes(option.value) || undefined}
                            aria-invalid={!!error}
                            className={cn(
                                pressedColors[colors[option.value] ?? 'primary'],
                                (fullWidth || layout) && 'flex-1',
                            )}
                        >
                            {icon && (
                                <Icon
                                    name={icon}
                                    aria-hidden="true"
                                    data-icon={hiddenButtonLabels ? undefined : 'inline-start'}
                                />
                            )}
                            <span className={cn(hiddenButtonLabels && 'sr-only')}>{option.label}</span>
                        </ToggleGroupItem>
                    );
                    if (!tooltip) return button;
                    return (
                        <Tooltip key={option.value}>
                            <TooltipTrigger render={button} />
                            <TooltipContent>{tooltip}</TooltipContent>
                        </Tooltip>
                    );
                })}
            </ToggleGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}
