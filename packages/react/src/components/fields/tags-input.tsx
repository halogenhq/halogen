import type { ComboboxQueryChangeReason } from '@ui-sdk/react/combobox';
import { useState } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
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
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, TagsInput } from '@/types';

/** Why the list closes when the person moves on from the input, which keeps the text they typed. */
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

/**
 * The field's tags, on UI SDK's Combobox with `multiple` and free values: each tag is a chip with a button that removes
 * it, Enter adds the text typed as a tag, Backspace in the empty input removes the last one, and the arrow keys move
 * between the chips. The input offers the field's `suggestions`. UI SDK empties the input when its list closes, so the
 * text left in it is added as the focus leaves or a press lands outside, as on Tab or a click on Save, and only Escape
 * drops it. A text column's `separator` also adds the tags typed or pasted before it. The value is the list of tags,
 * without blanks or repeats.
 */
export function TagsInputField(props: FieldProps<TagsInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, placeholder, helperText, separator, suggestions, readOnly } = component;
    const t = useTranslator();
    const anchor = useComboboxAnchor();
    const tags = Array.isArray(value) ? value.map(String) : [];
    const [query, setQuery] = useState('');

    /** Adds the tags in `typed`, split at the separator, and keeps `rest` in the input. */
    const add = (typed: string, rest = '') => {
        const added = (separator ? typed.split(separator) : [typed])
            .map((tag) => tag.trim())
            .filter((tag, index, all) => tag !== '' && !tags.includes(tag) && all.indexOf(tag) === index);
        setQuery(rest);
        if (added.length > 0) onChange([...tags, ...added]);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Combobox
                multiple
                allowCustomValue
                name={name}
                value={tags}
                onValueChange={(next) => onChange(next)}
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
                <ComboboxChips ref={anchor}>
                    <ComboboxValue>
                        {(chosen: string[]) =>
                            chosen.map((tag) => (
                                <ComboboxChip
                                    key={tag}
                                    value={tag}
                                    showRemove={!disabled && !readOnly}
                                    removeLabel={t('forms.fields.tags.remove', { label: tag })}
                                >
                                    {tag}
                                </ComboboxChip>
                            ))
                        }
                    </ComboboxValue>
                    <ComboboxChipsInput
                        id={id}
                        placeholder={placeholder ?? t('forms.fields.tags.placeholder')}
                        enterKeyHint="enter"
                        className="placeholder:text-muted-foreground"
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
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
