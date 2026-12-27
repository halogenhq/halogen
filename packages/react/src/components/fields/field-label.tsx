import {
    characterCount,
    colorClass,
    descriptionId,
    type FieldBase,
    type FieldSlot,
    type Select,
    hintId,
    showsRequiredMark,
} from '@halogenhq/core';
import { hasHelperText } from '@halogenhq/core/form-control';
import type { FormDataConvertible } from '@inertiajs/core';
import { createContext, use } from 'react';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { HintActions, useIsViewPage } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { PresenceAvatars, useLiveFields } from '@/components/presence-avatars';
import { Button } from '@/components/patterns/button';
import { FieldDescription, FieldLabel, FieldLegend } from '@/components/ui/field';
import { InputGroupAddon } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A row of filters names each control inside its box, in place of the line above it.
export const LabelsInside = createContext(false);

// Whether a control draws its own label, which it does for a label alone: a mark, a hint or a slot beside it needs the
// line of `FieldHeading`.
export function useLabelInside(component: FieldBase): boolean {
    const { hint, hintHtml, hintIcon, hiddenLabel, hintActions, afterLabel } = component;
    const isBare = !hint && !hintHtml && !hintIcon && !hiddenLabel && !hintActions?.length && !afterLabel?.length;
    return use(LabelsInside) && isBare && !showsRequiredMark(component);
}

// A select's chips take the start of its box, and a prefix the place before it.
export function hasRoomForLabel({ prefix, prefixIcon, suffix, suffixIcon, ...select }: Select): boolean {
    const hasChips =
        select.multiple && (select.relationship || select.searchResults || select.searchable || select.reorderable);
    return !prefix && !prefixIcon && !suffix && !suffixIcon && !hasChips;
}

// The label at the start of an input group, tied to its input.
export function InsideLabel({ label, id }: { label: string; id: string }) {
    return (
        <InputGroupAddon align="inline-start">
            <FieldLabel htmlFor={id} className="text-foreground" data-field-control={id}>
                {label}
            </FieldLabel>
        </InputGroupAddon>
    );
}

type Props = {
    component: FieldBase;
    id: string;
    // Names a group of controls, such as a radio's, with a legend instead of a label. A legend stays its fieldset's
    // first child, so the hint follows it rather than sharing its row.
    legendId?: string;
    className?: string;
};

// The mark sits outside the label, so the control's name stays the label's words. The row is one label line high, so
// that the controls of a row of fields start at one height, and a hint that doesn't fit beside the label wraps under
// it, from its start, rather than over the control.
// Puts what follows a fieldset's legend on the legend's line. A float takes the legend out of the fieldset's edge and
// into its content.
export const LEGEND_ROW = 'flex-row flex-wrap items-center gap-x-4 gap-y-2 [&>legend]:float-left [&>legend]:mb-0';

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
        <span className="flex min-h-5 flex-wrap items-center gap-x-2 gap-y-1">
            {(hint || hintHtml || hintIcon) && (
                <span
                    id={hintId(id)}
                    data-field-note=""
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
                    className={cn('mb-2 [[data-invalid=true]>&]:text-destructive', labelClass)}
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
            <span className="flex items-center gap-2">
                <span className="flex items-baseline">
                    {text}
                    {mark}
                </span>
                {slots}
            </span>
            {note}
        </div>
    );
}

// `label` names the group. When another user saved a value that conflicts with the user's, a button opens the choice of
// the value to keep.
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

const ROW = 'flex min-h-5 flex-wrap items-center justify-between gap-x-2 gap-y-1';

const ASTERISK = '*';

const MARK = 'text-sm leading-none font-medium text-destructive';

// Assistive technology skips the asterisk and reads "required".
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

// Under the id that `descriptionId` gives, so that the control is described by it. The character count ends its row.
export function FieldHelperText({
    component,
    id,
    value,
}: {
    component: FieldBase & { maxLength?: number | null };
    id: string;
    value?: FormDataConvertible;
}) {
    const { helperText, helperTextHtml, belowContent = [] } = component;
    const helper = hasHelperText(component) && (
        <FieldDescription id={descriptionId(id)} data-field-note="" className="min-w-0 flex-1">
            {helperTextHtml ? <Html html={helperTextHtml} /> : helperText}
        </FieldDescription>
    );
    const counts = belowContent?.some((slot) => slot.type === 'characterCount');
    const below = helper ? belowContent?.filter((slot) => slot.type !== 'characterCount') : belowContent;
    return (
        <>
            {helper && counts ? (
                <div className="flex items-baseline gap-3 text-sm text-muted-foreground">
                    {helper}
                    <CharacterCount value={value} max={component.maxLength} />
                </div>
            ) : (
                helper
            )}
            {!!below?.length && (
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
                    {below.map((slot, index) =>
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

// Turns red past `max`.
function CharacterCount({ value, max }: { value?: FormDataConvertible; max?: number | null }) {
    const t = useTranslator();
    const count = characterCount(value);
    return (
        <span
            dir={max == null ? undefined : 'ltr'}
            className={cn('ms-auto shrink-0 tabular-nums', max != null && count > max && 'text-destructive')}
        >
            {max == null
                ? t('forms.fields.character_count', { count })
                : t('forms.fields.character_count_max', { count, max })}
        </span>
    );
}

// The server rendered it from Markdown and sanitized it.
function Html({ html }: { html: string }) {
    return (
        <span
            className="[&_a]:text-primary-text [&_a]:underline [&_a]:underline-offset-2 [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono"
            dangerouslySetInnerHTML={{ __html: html }}
        />
    );
}
