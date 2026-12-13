import { colorClass, errorId, type FieldProps, type SplitKey, type TagsInput } from '@halogenhq/core';
import type { ComboboxQueryChangeReason } from '@ui-sdk/react/combobox';
import { ArrowLeftIcon, ArrowRightIcon } from 'lucide-react';
import { useId, useState, type KeyboardEvent } from 'react';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { ChipRemove } from '@/components/patterns/chip-remove';
import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxItem,
    ComboboxList,
    ComboboxValue,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { Field, FieldError } from '@/components/ui/field';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** Why the list closes when the person moves on from the input, which keeps the text they typed. */
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

/** A chip's color, which the field's `color` sets. */
/**
 * The field's tags, on UI SDK's Combobox with `multiple` and free values: each tag is a chip with a button that removes
 * it, Enter adds the text typed as a tag, Backspace in the empty input removes the last one, and the arrow keys move
 * between the chips. The input offers the field's `suggestions`. UI SDK empties the input when its list closes, so the
 * text left in it is added as the focus leaves or a press lands outside, as on Tab or a click on Save, and only Escape
 * drops it. A text column's `separator` also adds the tags typed or pasted before it, as each of the field's
 * `splitKeys` does, Tab only while the input holds text. Each chip shows the tag between the field's `tagPrefix` and
 * `tagSuffix`, in its `color`, and once `maxItems` tags are added, the input takes no more. In a `reorderable` field,
 * the user drags a tag by the handle in its chip, or moves it with the handle's keys, which screen readers announce,
 * and with `reorderableWithButtons`, with the chip's back and forward buttons too. The value is the list of tags,
 * without blanks or repeats.
 */
export function TagsInputField(props: FieldProps<TagsInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, placeholder, separator, suggestions, readOnly, tagPrefix, tagSuffix, splitKeys, maxItems } =
        component;
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const tags = Array.isArray(value) ? value.map(String) : [];
    const [query, setQuery] = useState('');
    const editable = !disabled && !readOnly;
    const sortable = editable && !!component.reorderable;
    const instructions = useId();

    /** Adds the tags in `typed`, split at the separator, and keeps `rest` in the input. */
    const add = (typed: string, rest = '') => {
        const added = (separator ? typed.split(separator) : [typed])
            .map((tag) => tag.trim())
            .filter((tag, index, all) => tag !== '' && !tags.includes(tag) && all.indexOf(tag) === index)
            .slice(0, maxItems == null ? undefined : Math.max(0, maxItems - tags.length));
        setQuery(rest);
        if (added.length > 0) onChange([...tags, ...added]);
    };
    const split = (event: KeyboardEvent<HTMLInputElement>) => {
        if (event.nativeEvent.isComposing || !splitKeys?.includes(event.key as SplitKey)) return;
        if (event.key === 'Tab' && query.trim() === '') return;
        event.preventDefault();
        add(query);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Combobox
                multiple
                allowCustomValue
                announcement={announcement}
                name={name}
                value={tags}
                onValueChange={(next) => {
                    if (maxItems == null || next.length <= maxItems) onChange(next);
                }}
                query={query}
                onQueryChange={(typed, details) => {
                    if (LEAVING.has(details.reason)) return add(query);
                    const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
                    if (!separator || end < 0) return setQuery(typed);
                    add(typed.slice(0, end), typed.slice(end + separator.length));
                }}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
            >
                <ComboboxChips ref={anchor} className={controlState({ readOnly, disabled })}>
                    <ComboboxValue>
                        {(chosen: string[]) => {
                            const move = (index: number, to: number) => {
                                const next = [...chosen];
                                next.splice(to, 0, ...next.splice(index, 1));
                                onChange(next);
                            };
                            const chip = (tag: string, index: number) => (
                                <ComboboxChip
                                    key={tag}
                                    value={tag}
                                    showRemove={false}
                                    // The registry dims and locks a chip that holds a disabled button, as a
                                    // disabled field's chips do; a move button disabled at either end of the list
                                    // leaves its chip as it is.
                                    className={cn(
                                        component.color && colorClass(component.color, 'subtle'),
                                        sortable && 'ps-0',
                                        sortable &&
                                            component.reorderableWithButtons &&
                                            'has-disabled:pointer-events-auto has-disabled:cursor-auto has-disabled:opacity-100',
                                    )}
                                    render={sortable ? <SortableItem value={tag} /> : undefined}
                                >
                                    {sortable && (
                                        <SortableHandle
                                            value={tag}
                                            label={tag}
                                            instructions={instructions}
                                            size="icon-xs"
                                        />
                                    )}
                                    {tagPrefix}
                                    {tag}
                                    {tagSuffix}
                                    {sortable && component.reorderableWithButtons && (
                                        <>
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="icon-xs"
                                                disabled={index === 0}
                                                aria-label={t('forms.fields.tags.move_back', {
                                                    label: tag,
                                                })}
                                                onClick={() => move(index, index - 1)}
                                            >
                                                <ArrowLeftIcon aria-hidden="true" className="rtl:rotate-180" />
                                            </Button>
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="icon-xs"
                                                disabled={index === chosen.length - 1}
                                                aria-label={t('forms.fields.tags.move_forward', {
                                                    label: tag,
                                                })}
                                                onClick={() => move(index, index + 1)}
                                            >
                                                <ArrowRightIcon aria-hidden="true" className="rtl:rotate-180" />
                                            </Button>
                                        </>
                                    )}
                                    {editable && <ChipRemove label={t('forms.fields.tags.remove', { label: tag })} />}
                                </ComboboxChip>
                            );
                            if (!sortable) return chosen.map(chip);
                            return (
                                <SortableList
                                    keys={chosen}
                                    onReorder={onChange}
                                    labelOf={(tag) => tag}
                                    orientation="grid"
                                    className="contents"
                                >
                                    {(order) => order.map((tag) => chip(tag, chosen.indexOf(tag)))}
                                </SortableList>
                            );
                        }}
                    </ComboboxValue>
                    <ComboboxChipsInput
                        id={id}
                        placeholder={placeholder ?? t('forms.fields.tags.placeholder')}
                        enterKeyHint="enter"
                        onKeyDown={split}
                        className="placeholder:text-muted-foreground max-md:text-base"
                        onBlur={onBlur}
                        aria-invalid={!!error}
                        aria-describedby={ariaDescribedBy}
                    />
                </ComboboxChips>
                <ComboboxContent anchor={anchor}>
                    <ComboboxList>
                        {(suggestions ?? []).map((suggestion) => (
                            <ComboboxItem key={suggestion} value={suggestion}>
                                {suggestion}
                            </ComboboxItem>
                        ))}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            {sortable && <SortableInstructions id={instructions} />}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
