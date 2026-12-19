import { colorClass, errorId, type ActionSize, type FieldProps, type ToggleButtons } from '@halogenhq/core';
import { balancedColumns, choiceLayout, gridColumns } from '@halogenhq/core/grid';
import { useLayoutEffect, useRef, useState, type CSSProperties, type RefObject } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { toKey } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { FieldError, FieldSet } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const sizes: Record<ActionSize, 'sm' | 'default' | 'lg'> = { xs: 'sm', sm: 'sm', md: 'default', lg: 'lg' };

// The density's heights, which win over the registry's beside them in the stylesheet.
const heights: Record<ActionSize, string> = {
    xs: 'h-control-sm min-w-control-sm',
    sm: 'h-control-sm min-w-control-sm',
    md: 'h-control min-w-control',
    lg: 'h-control-lg min-w-control-lg',
};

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
    const parts = useParts(group, !!grouped && !layout);
    const joined = !!grouped && !layout && !parts;
    const spacing = joined ? 0 : 2;
    const balanced = parts?.columns;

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
                className={cn(
                    !joined && 'flex-wrap',
                    balanced && 'grid',
                    (fullWidth || layout) && 'w-full',
                    layout?.className,
                )}
                // The registry's group sets its gap through a style that one of its own replaces whole.
                {...(layout && { style: { ...layout.style, '--gap': spacing } as CSSProperties })}
                {...(balanced && {
                    style: {
                        gridTemplateColumns: `repeat(${balanced}, max-content)`,
                        '--gap': spacing,
                    } as CSSProperties,
                })}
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
                                heights[component.size ?? 'md'],
                                colorClass(colors[option.value] ?? 'primary', 'pressed'),
                                // The item stays focusable when disabled, so it carries data-disabled rather than :disabled.
                                'data-disabled:opacity-50 data-pressed:selected-segment',
                                // Animating padding and shared borders would measure a partially joined row.
                                grouped && 'transition-colors',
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
                            <TooltipContent container={body}>{tooltip}</TooltipContent>
                        </Tooltip>
                    );
                })}
            </ToggleGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

// Wrapped buttons have different padding and borders. Retry the joined layout when the field changes
// width, since a font or a different set of labels can invalidate the previous measurement. Parted, the buttons then
// take balanced rows, measured as they wrap, so that none is left alone on the last.
function useParts(group: RefObject<HTMLDivElement | null>, joins: boolean) {
    const [parts, setParts] = useState<{ columns: number | null } | null>(null);
    useLayoutEffect(() => {
        const element = group.current;
        const field = element?.parentElement;
        if (!joins || !element || !field) return;
        const width = field.clientWidth;
        const measure = () => {
            if (!parts) {
                if (element.scrollWidth > field.clientWidth) setParts({ columns: null });
            } else if (field.clientWidth !== width) setParts(null);
            else if (parts.columns === null) {
                const widths = [...element.children].map((button) => button.getBoundingClientRect().width);
                const gap = parseFloat(getComputedStyle(element).columnGap) || 0;
                const columns = balancedColumns(widths, gap, field.clientWidth);
                if (columns) setParts({ columns });
            }
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(field);
        if (!parts) observer.observe(element);
        return () => observer.disconnect();
    }, [group, joins, parts]);
    return joins ? parts : null;
}
