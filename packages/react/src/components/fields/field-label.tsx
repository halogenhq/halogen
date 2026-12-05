import { cn } from 'cn';
import { HintActions } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { FieldLabel, FieldLegend } from '@/components/ui/field';
import { hintId } from '@/lib/form-store';
import type { FieldBase } from '@/types';

type Props = {
    component: FieldBase;
    /** The id of the control that the label names. */
    id: string;
    /**
     * The id of the legend that names a group of controls, such as a radio's, which it renders instead of a label. A
     * legend stays its fieldset's first child, so the hint follows it rather than sharing its row.
     */
    legendId?: string;
    className?: string;
};

/**
 * A field's label, which `hiddenLabel` leaves to screen readers, with the field's `hint`, `hintIcon` and hint actions
 * at the end of its row. The hint has the id that `hintId` gives, so that the control can be described by it.
 */
export function FieldHeading({ component, id, legendId, className }: Props) {
    const { label, hint, hintIcon, hiddenLabel, hintActions } = component;
    const labelClass = cn(hiddenLabel && 'sr-only', className);
    const note = (hint || hintIcon || !!hintActions?.length) && (
        <span className="ms-auto flex items-center gap-2">
            {(hint || hintIcon) && (
                <span id={hintId(id)} className="flex items-center gap-1 text-sm text-muted-foreground">
                    {hintIcon && <Icon name={hintIcon} aria-hidden="true" className="size-3.5" />}
                    {hint}
                </span>
            )}
            <HintActions actions={hintActions} />
        </span>
    );
    if (legendId) {
        return (
            <>
                <FieldLegend id={legendId} variant="label" className={labelClass}>
                    {label}
                </FieldLegend>
                {note}
            </>
        );
    }
    const text = (
        <FieldLabel htmlFor={id} className={labelClass}>
            {label}
        </FieldLabel>
    );
    return note ? (
        <div className="flex items-center gap-2">
            {text}
            {note}
        </div>
    ) : (
        text
    );
}
