import { errorId, type DateRangePicker, type DateTimePicker, type FieldProps } from '@halogenhq/core';
import { zoneNote, type Parts } from '@halogenhq/core/date-time';
import {
    createDatePickerController,
    DatePicker,
    DatePickerContent,
    DatePickerInput,
    DatePickerTrigger,
} from '@ui-sdk/react/date-picker';
import { CalendarIcon } from 'lucide-react';
import { useMemo, useRef, useState } from 'react';
import {
    calendarProps,
    inputWidth,
    POPUP,
    TimeControl,
    usePickerParts,
    usePickerZone,
    ZoneNote,
} from '@/components/fields/date-time-picker';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { FieldHeading } from '@/components/fields/field-label';
import { CalendarMonths } from '@/components/patterns/calendar-months';
import { FieldDescription, FieldError, FieldLegend, FieldSet } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

/** One end of a range: the picker of its column, with the props that write the column. */
export type RangeEnd = FieldProps<DateTimePicker>;

// One calendar picks both ends, so a range is whole or empty: a date typed at one end alone writes nothing, and once its
// input is left the other end says that it is empty.
export function DateRangePickerField({
    component,
    start,
    end,
}: {
    component: DateRangePicker;
    start: RangeEnd;
    end: RangeEnd;
}) {
    const t = useTranslator();
    const controller = useMemo(() => createDatePickerController(), []);
    const [row, setRow] = useState<HTMLElement | null>(null);
    const zone = usePickerZone(start.component);
    const [startParts, changeStart] = usePickerParts(start.component, start.value, start.onChange, zone);
    const [endParts, changeEnd] = usePickerParts(end.component, end.value, end.onChange, zone);
    const locale = useFormattingLocale();
    const offset = zoneNote(start.component, startParts, zone, locale);
    const zoneId = offset ? `${start.id}-time-zone` : undefined;
    const helperId = component.helperText ? `${start.id}-range-description` : undefined;
    const legendId = `${start.id}-range`;
    const range = startParts.date !== null && endParts.date !== null ? [startParts.date, endParts.date] : null;
    // Which ends hold text, read when an input is left or committed with Enter, for the values the range showed then:
    // a range that the form resets shows its own ends again.
    const inputs = useRef<Record<'start' | 'end', HTMLInputElement | null>>({ start: null, end: null });
    const shown = `${start.value}|${end.value}`;
    const [typed, setTyped] = useState({ shown, start: false, end: false });
    const lone = typed.shown === shown && range === null && typed.start !== typed.end;
    const note = () => setTyped({ shown, start: !!inputs.current.start?.value, end: !!inputs.current.end?.value });
    const focused = start.component.defaultFocusedDate;
    const disabled = start.disabled && end.disabled;
    const readOnly = start.component.readOnly ?? undefined;
    const ends = [
        { field: start, parts: startParts, change: changeStart, isEnd: false },
        { field: end, parts: endParts, change: changeEnd, isEnd: true },
    ];

    return (
        <FieldSet
            aria-labelledby={legendId}
            data-halogen-field="DateRangePicker"
            data-halogen-state={start.error || end.error ? 'invalid' : 'valid'}
            data-invalid={!!(start.error || end.error)}
            className="gap-2"
        >
            <FieldLegend id={legendId} variant="label">
                {component.label}
            </FieldLegend>
            <DatePicker
                locale={locale}
                mode="range"
                value={range as [string, string] | null}
                onValueChange={(next) => {
                    const [from, to] = Array.isArray(next) ? next : [null, null];
                    changeStart({ ...startParts, date: from });
                    changeEnd({ ...endParts, date: to });
                }}
                {...calendarProps(start.component, zone)}
                defaultMonth={(startParts.date ?? focused)?.slice(0, 7)}
                disabled={disabled}
                readOnly={readOnly}
                controller={controller}
            >
                <div ref={setRow} className="flex flex-wrap items-start gap-x-3 gap-y-2">
                    {ends.map(({ field, parts, change, isEnd }) => {
                        // The start's button is the range's own trigger, named by the range; the end's by its column.
                        const chooseLabel = t('forms.fields.date.choose', {
                            label: isEnd ? field.component.label : component.label,
                        });
                        const empty = lone && (isEnd ? typed.start : typed.end);
                        const error =
                            field.error ??
                            (empty ? t('forms.fields.date.range_incomplete', { label: field.component.label }) : null);
                        const describedBy =
                            [zoneId, helperId, field.ariaDescribedBy, empty && !field.error && errorId(field.id)]
                                .filter(Boolean)
                                .join(' ') || undefined;
                        return (
                            <div
                                key={field.id}
                                data-halogen-field="DateTimePicker"
                                data-halogen-state={error ? 'invalid' : 'valid'}
                                className="flex min-w-0 flex-col gap-2"
                            >
                                <FieldHeading component={field.component} id={field.id} />
                                <div className="flex flex-wrap items-center gap-2">
                                    <InputGroup
                                        className={cn(
                                            'h-control max-w-(--input-width)',
                                            controlState({ readOnly, disabled }),
                                        )}
                                        style={inputWidth(field.component)}
                                    >
                                        <DatePickerInput
                                            end={isEnd}
                                            ref={(input) => {
                                                inputs.current[isEnd ? 'end' : 'start'] = input;
                                            }}
                                            id={field.id}
                                            required={field.component.required}
                                            onBlur={() => {
                                                note();
                                                field.onBlur?.();
                                            }}
                                            onKeyDown={(event) => event.key === 'Enter' && note()}
                                            aria-invalid={!!error}
                                            aria-describedby={describedBy}
                                            render={<InputGroupInput className={groupControlState({ disabled })} />}
                                        />
                                        <InputGroupAddon align="inline-end">
                                            {isEnd ? (
                                                // The picker's trigger is one part, the start's; the end's opens it too.
                                                <InputGroupButton
                                                    size="icon-xs"
                                                    aria-haspopup="dialog"
                                                    aria-label={chooseLabel}
                                                    disabled={field.disabled}
                                                    onClick={() => controller.toggle()}
                                                >
                                                    <CalendarIcon aria-hidden="true" />
                                                </InputGroupButton>
                                            ) : (
                                                <DatePickerTrigger
                                                    aria-label={chooseLabel}
                                                    render={<InputGroupButton size="icon-xs" variant="ghost" />}
                                                >
                                                    <CalendarIcon aria-hidden="true" />
                                                </DatePickerTrigger>
                                            )}
                                        </InputGroupAddon>
                                    </InputGroup>
                                    {!field.component.withoutTime && (
                                        <TimeControl
                                            component={field.component}
                                            label={field.component.label}
                                            value={parts.time}
                                            onChange={(time) => change({ ...parts, time } satisfies Parts)}
                                            onBlur={field.onBlur}
                                            describedBy={describedBy}
                                            invalid={!!error}
                                            disabled={field.disabled}
                                        />
                                    )}
                                    {isEnd && offset && <ZoneNote id={zoneId!} offset={offset} />}
                                </div>
                                <FieldError id={errorId(field.id)}>{error}</FieldError>
                            </div>
                        );
                    })}
                </div>
                <DatePickerContent anchor={row} className={POPUP}>
                    <CalendarMonths />
                </DatePickerContent>
            </DatePicker>
            {component.helperText && <FieldDescription id={helperId}>{component.helperText}</FieldDescription>}
        </FieldSet>
    );
}
