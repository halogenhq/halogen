import {
    isBlankText,
    trim,
    colorClass,
    errorId,
    type FieldProps,
    type SplitKey,
    type TagsInput,
} from '@halogenhq/core';
import type { ComboboxQueryChangeReason } from '@ui-sdk/react/combobox';
import { useState, type KeyboardEvent } from 'react';
import { chipsBox, controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ValueChips } from '@/components/fields/value-chips';
import {
    Combobox,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxItem,
    ComboboxList,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { Field, FieldError } from '@/components/ui/field';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The list closes as the person moves on from the input, which keeps the text they typed.
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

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

    // Splits `typed` at the separator, and keeps `rest` in the input.
    const add = (typed: string, rest = '') => {
        const added = (separator ? typed.split(separator) : [typed])
            .map(trim)
            .filter((tag, index, all) => tag !== '' && !tags.includes(tag) && all.indexOf(tag) === index)
            .slice(0, maxItems == null ? undefined : Math.max(0, maxItems - tags.length));
        setQuery(rest);
        if (added.length > 0) onChange([...tags, ...added]);
    };
    const split = (event: KeyboardEvent<HTMLInputElement>) => {
        if (event.nativeEvent.isComposing || !splitKeys?.includes(event.key as SplitKey)) return;
        if (event.key === 'Tab' && isBlankText(query)) return;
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
                <ComboboxChips ref={anchor} className={cn(chipsBox, controlState({ readOnly, disabled }))}>
                    <ValueChips
                        nameOf={(tag) => tag}
                        removeLabel={editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined}
                        onReorder={editable && component.reorderable ? onChange : undefined}
                        buttons={!!component.reorderableWithButtons}
                        className={component.color ? colorClass(component.color, 'subtle') : 'bg-secondary'}
                    >
                        {(tag) => (
                            <>
                                {tagPrefix}
                                {tag}
                                {tagSuffix}
                            </>
                        )}
                    </ValueChips>
                    <ComboboxChipsInput
                        id={id}
                        placeholder={editable ? (placeholder ?? t('forms.fields.tags.placeholder')) : undefined}
                        enterKeyHint="enter"
                        onKeyDown={editable ? split : undefined}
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
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
