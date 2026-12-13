import {
    characterCount,
    colorClass,
    descriptionId,
    type FieldBase,
    type FieldSlot,
    hintId,
    showsRequiredMark,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { HintActions, useIsViewPage } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { PresenceAvatars, useLiveFields } from '@/components/presence-avatars';
import { Button } from '@/components/ui/button';
import { FieldDescription, FieldLabel, FieldLegend } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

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
 * A field's label, which `hiddenLabel` leaves to screen readers, then the required mark of a field that the page
 * requires, the `afterLabel` slots, in a live record form the avatars of the others in the field and who saved a value
 * of it that conflicts with the user's, and at the end of its row the field's `hint`, with its color, its icon and the
 * icon's tooltip, and its hint actions. The hint has the id that `hintId` gives, so that the control can be described
 * by it. The label or legend carries its control's id as `data-field-control`, by which the form finds the field that
 * holds the focus. The mark sits outside the label, so the control's name stays the label's words: the asterisk is
 * hidden from assistive technology, which hears "required" from the visually hidden text and the control's own
 * `required`.
 *
 * The heading's row is one label line high whatever it holds: the mark adds no height, and the slots and the hint,
 * whose icons and action buttons may be taller, center on the line rather than grow it, so that the controls of a row
 * of fields start at one height. A row too narrow for its label and its hint, as an inline label's column can be,
 * wraps the hint under the label rather than over the control beside it.
 */
export function FieldHeading({ component, id, legendId, className }: Props) {
    const { label, hint, hintHtml, hintIcon, hintIconTooltip, hintColor, hiddenLabel, hintActions, afterLabel } =
        component;
    const viewing = useIsViewPage();
    const labelClass = cn(hiddenLabel && 'sr-only', viewing && ENTRY_LABEL, className);
    const mark = showsRequiredMark(component) && <RequiredMark />;
    const live = useLiveIndicators(id, label);
    const slots = (!!afterLabel?.length || live) && (
        <span className="flex h-5 items-center gap-1.5">
            {afterLabel?.map((slot, index) => slot.type === 'text' && <Slot key={index} slot={slot} />)}
            {live}
        </span>
    );
    const icon = hintIcon && <Icon name={hintIcon} aria-hidden="true" className="size-3.5" />;
    const note = (hint || hintHtml || hintIcon || !!hintActions?.length) && (
        <span className="ms-auto flex h-5 items-center gap-2">
            {(hint || hintHtml || hintIcon) && (
                <span
                    id={hintId(id)}
                    className={cn(
                        'flex items-center gap-1 text-sm',
                        hintColor ? colorClass(hintColor, 'text') : 'text-muted-foreground',
                    )}
                >
                    {icon && hintIconTooltip ? (
                        <Tooltip toggleable type="label">
                            <TooltipTrigger className="inline-flex rounded-sm hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">
                                {icon}
                            </TooltipTrigger>
                            <TooltipContent>{hintIconTooltip}</TooltipContent>
                        </Tooltip>
                    ) : (
                        icon
                    )}
                    {hintHtml ? <Html html={hintHtml} /> : hint}
                </span>
            )}
            <HintActions actions={hintActions} />
        </span>
    );
    if (legendId) {
        return (
            <>
                <FieldLegend
                    id={legendId}
                    variant="label"
                    // A fieldset colours nothing when it's invalid, where a field colours its label. The legend is
                    // no flex item, so its margin alone sets it as far over the control as a label's gap.
                    className={cn(
                        'mb-2 [[data-invalid=true]>&]:text-destructive',
                        viewing && 'data-[variant=label]:text-xs',
                        labelClass,
                    )}
                    data-field-control={id}
                >
                    {label}
                    {mark && (
                        <span aria-hidden="true" className={MARK}>
                            {ASTERISK}
                        </span>
                    )}
                </FieldLegend>
                {mark && <span className="sr-only">{mark}</span>}
                {(slots || note) && (
                    <div className={ROW}>
                        {slots}
                        {note}
                    </div>
                )}
            </>
        );
    }
    const text = (
        <FieldLabel htmlFor={id} className={labelClass} data-field-control={id}>
            {label}
        </FieldLabel>
    );
    if (!mark && !slots && !note) return hiddenLabel ? text : <div className={ROW}>{text}</div>;
    return (
        <div className={ROW}>
            <span className="flex items-baseline">
                {text}
                {mark}
            </span>
            {slots}
            {note}
        </div>
    );
}

/**
 * In a live record form, the others in the field whose control's id is `id`, in a group that its `label` names, and,
 * when another user saved a value of it that conflicts with the user's, who did, as a button that opens the choice of
 * the value to keep; nothing when neither is.
 */
function useLiveIndicators(id: string, label: string) {
    const live = useLiveFields();
    const t = useTranslator();
    if (!live) return null;
    const focused = live.focusedOn(id);
    const conflict = live.conflictOf(id);
    if (focused.length === 0 && !conflict) return null;
    const name = conflict?.by?.name ?? t('realtime.someone');
    return (
        <>
            <PresenceAvatars members={focused} size="sm" label={t('realtime.in_field', { label })} />
            {conflict && (
                <Button type="button" variant="outline" size="xs" onClick={live.review}>
                    {t('realtime.saved_value', { name })}
                </Button>
            )}
        </>
    );
}

/** A heading's row, one label line high at least. */
const ROW = 'flex min-h-5 flex-wrap items-center gap-2';

const ASTERISK = '*';

/** The asterisk's look, in a label's row and in a legend alike. */
const MARK = 'text-sm leading-none font-medium text-danger-text';

/** The mark of a required field: an asterisk that assistive technology skips, and "required" for it alone. */
export function RequiredMark() {
    const t = useTranslator();
    return (
        <>
            <span aria-hidden="true" className={MARK}>
                {ASTERISK}
            </span>
            <span className="sr-only">{t('forms.fields.required')}</span>
        </>
    );
}

/**
 * What a field shows under its control: its helper text, words or the server's sanitized HTML, with the id that
 * `descriptionId` gives so that the control is described by it, then its `belowContent` slots, such as a count of the
 * characters that `value` holds.
 */
export function FieldHelperText({
    component,
    id,
    value,
}: {
    component: FieldBase & { maxLength?: number | null };
    id: string;
    value?: FormDataConvertible;
}) {
    const { helperText, helperTextHtml, belowContent } = component;
    return (
        <>
            {(helperText || helperTextHtml) && (
                <FieldDescription id={descriptionId(id)}>
                    {helperTextHtml ? <Html html={helperTextHtml} /> : helperText}
                </FieldDescription>
            )}
            {!!belowContent?.length && (
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted-foreground">
                    {belowContent.map((slot, index) =>
                        slot.type === 'characterCount' ? (
                            <CharacterCount key={index} value={value} max={component.maxLength} />
                        ) : (
                            <Slot key={index} slot={slot} />
                        ),
                    )}
                </div>
            )}
        </>
    );
}

/** Whether the field shows a helper text, words or HTML, which describes its control. */
export function hasHelperText(component: FieldBase) {
    return !!(component.helperText || component.helperTextHtml);
}

/** Whether the field shows a hint, words, HTML or an icon, which describes its control. */
export function hasHint(component: FieldBase) {
    return !!(component.hint || component.hintHtml || component.hintIcon);
}

/** A text or an icon slot, in its color. */
function Slot({ slot }: { slot: Exclude<FieldSlot, { type: 'characterCount' }> }) {
    return (
        <span
            className={cn(
                'inline-flex items-center gap-1 text-sm',
                slot.color ? colorClass(slot.color, 'text') : 'text-muted-foreground',
            )}
        >
            {slot.icon && <Icon name={slot.icon} aria-hidden="true" className="size-3.5" />}
            {slot.html ? <Html html={slot.html} /> : slot.text}
        </span>
    );
}

/** How many characters the value holds, out of the field's `maxLength`, past which it turns red. */
function CharacterCount({ value, max }: { value?: FormDataConvertible; max?: number | null }) {
    const t = useTranslator();
    const count = characterCount(value);
    return (
        <span className={cn('ms-auto tabular-nums', max != null && count > max && 'text-danger-text')}>
            {max == null
                ? t('forms.fields.character_count', { count })
                : t('forms.fields.character_count_max', { count, max })}
        </span>
    );
}

/** HTML that the server rendered from Markdown and sanitized. */
function Html({ html }: { html: string }) {
    return (
        <span
            className="[&_a]:text-primary-text [&_a]:underline [&_a]:underline-offset-2 [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono"
            dangerouslySetInnerHTML={{ __html: html }}
        />
    );
}
