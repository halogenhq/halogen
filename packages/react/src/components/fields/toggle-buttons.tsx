import { colorClass, errorId, type ActionSize, type FieldProps, type ToggleButtons } from '@halogenhq/core';
import { useLayoutEffect, useRef, useState, type CSSProperties, type RefObject } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { choiceLayout, gridColumns } from '@/components/fields/grid';
import { toKey } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { FieldError, FieldSet } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** The toggle's size for each of an action's: the form's controls are `md`. */
const sizes: Record<ActionSize, 'sm' | 'default' | 'lg'> = { xs: 'sm', sm: 'sm', md: 'default', lg: 'lg' };

// Buttons under the field's label, one per option, with its icon, its tooltip and, while chosen, its colour, in the
// field's `columns` or stretched to its width with `fullWidth`. `grouped` joins them into one segmented row while the
// row fits the field; once it doesn't, they part into separate buttons that wrap, as ungrouped ones do, since a
// joined row can't wrap without tearing its shared borders. Arrows move along the row either way. With
// `hiddenButtonLabels`, a button shows its icon alone and its label still names it. A disabled option's button shows
// but can't be pressed. The value is the chosen option's, a boolean for a `boolean` field, or `null`, which only a
// nullable column takes back by pressing the chosen button again; with `multiple`, the chosen options' values. A
// `boolean` field without options offers `true` and `false` in the locale's words.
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
    const group = useRef<HTMLDivElement>(null);
    const parted = useParts(group, !!grouped && !layout);
    const joined = !!grouped && !parted;
    const spacing = joined ? 0 : 2;

    const choose = (next: string[]) => {
        if (multiple) return onChange(next);
        const option = next.find((candidate) => candidate !== chosen) ?? next[0];
        if (option === undefined) return nullable ? onChange(null) : undefined;
        onChange(boolean ? option === 'true' : option);
    };

    return (
        // A fieldset is at least as wide as its content, so without `min-w-0` the joined row would widen the field
        // past its column rather than part.
        <FieldSet data-invalid={!!error} className="min-w-0">
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            <ToggleGroup
                ref={group}
                id={id}
                multiple={!!multiple}
                value={pressed}
                onValueChange={choose}
                onBlur={onBlur}
                disabled={disabled}
                variant="outline"
                size={sizes[component.size ?? 'md']}
                spacing={spacing}
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className={cn(!joined && 'flex-wrap', (fullWidth || layout) && 'w-full', layout?.className)}
                // The registry's group sets its gap through a style that one of its own replaces whole.
                {...(layout && { style: { ...layout.style, '--gap': spacing } as CSSProperties })}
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
                                colorClass(colors[option.value] ?? 'primary', 'pressed'),
                                // The item stays focusable when disabled, so it carries data-disabled rather than :disabled.
                                'data-disabled:opacity-50',
                                (fullWidth || layout) && 'flex-1',
                                // Columns filled top to bottom flow blocks, which an inline button isn't.
                                layout && gridDirection === 'column' && 'flex w-full',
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
                            {/* In place, it would be the group's last child and take the joined buttons' end corners. */}
                            <TooltipContent container={document.body}>{tooltip}</TooltipContent>
                        </Tooltip>
                    );
                })}
            </ToggleGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

// Whether a joined group parts: once its row is wider than the field, until the field holds that width again. The
// row's width is measured while it is joined, since parted buttons wrap to the field's width.
function useParts(group: RefObject<HTMLDivElement | null>, joins: boolean) {
    const [parted, setParted] = useState(false);
    const row = useRef(0);
    useLayoutEffect(() => {
        const element = group.current;
        const field = element?.parentElement;
        if (!joins || !element || !field) return;
        const measure = () => {
            if (element.dataset.spacing === '0') {
                if (element.scrollWidth <= field.clientWidth) return;
                row.current = element.scrollWidth;
                setParted(true);
            } else if (field.clientWidth >= row.current) {
                setParted(false);
            }
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(field);
        observer.observe(element);
        return () => observer.disconnect();
    }, [joins]);
    return joins && parted;
}
