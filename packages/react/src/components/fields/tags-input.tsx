import { XIcon } from 'lucide-react';
import { useState, type ClipboardEvent, type KeyboardEvent } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { Badge } from '@/components/ui/badge';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupInput } from '@/components/ui/input-group';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, TagsInput } from '@/types';

/**
 * The field's tags, each with a button that removes it, before an input that adds the text typed into it as a tag on
 * Enter or when it loses the focus, and Backspace in the empty input removes the last tag. A text column's
 * `separator` also adds the tags typed or pasted before it. The input offers the field's `suggestions`. The value is
 * the list of tags, without blanks or repeats.
 */
export function TagsInputField(props: FieldProps<TagsInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, placeholder, helperText, separator, suggestions, readOnly } = component;
    const t = useTranslator();
    const tags = Array.isArray(value) ? value.map(String) : [];
    const [text, setText] = useState('');
    const offered = (suggestions ?? []).filter((suggestion) => !tags.includes(suggestion));
    const suggestionsId = suggestions?.length ? `${id}-suggestions` : undefined;
    const locked = disabled || !!readOnly;

    /** Adds the tags in `typed`, split at the separator, and keeps the text after the last one typed. */
    const add = (typed: string, keep = '') => {
        const added = (separator ? typed.split(separator) : [typed])
            .map((tag) => tag.trim())
            .filter((tag, index, all) => tag !== '' && !tags.includes(tag) && all.indexOf(tag) === index);
        setText(keep);
        if (added.length > 0) onChange([...tags, ...added]);
    };
    const remove = (tag: string) => onChange(tags.filter((candidate) => candidate !== tag));

    const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
        if (event.key === 'Enter') {
            event.preventDefault();
            add(text);
        } else if (event.key === 'Backspace' && text === '' && tags.length > 0) {
            remove(tags[tags.length - 1]);
        }
    };
    const onPaste = (event: ClipboardEvent<HTMLInputElement>) => {
        const pasted = event.clipboardData.getData('text');
        if (!separator || !pasted.includes(separator)) return;
        event.preventDefault();
        add(text + pasted);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <InputGroup aria-disabled={disabled || undefined} className="h-auto min-h-8 flex-wrap gap-1 py-1 ps-1">
                {tags.map((tag) => (
                    <Badge key={tag} variant="secondary" className="h-6 gap-0.5 pe-0.5">
                        {tag}
                        {!locked && (
                            <button
                                type="button"
                                className="inline-flex size-4 items-center justify-center rounded-full outline-none hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring/50"
                                aria-label={t('forms.fields.tags.remove', { label: tag })}
                                onClick={() => remove(tag)}
                            >
                                <XIcon aria-hidden="true" />
                            </button>
                        )}
                    </Badge>
                ))}
                <InputGroupInput
                    id={id}
                    name={name}
                    value={text}
                    disabled={disabled}
                    readOnly={readOnly ?? undefined}
                    placeholder={placeholder ?? t('forms.fields.tags.placeholder')}
                    list={suggestionsId}
                    enterKeyHint="enter"
                    className="h-6 min-w-24 flex-1 px-1.5"
                    onChange={(event) => {
                        const typed = event.target.value;
                        const end = separator ? typed.lastIndexOf(separator) : -1;
                        if (!separator || end < 0) return setText(typed);
                        add(typed.slice(0, end), typed.slice(end + separator.length));
                    }}
                    onKeyDown={onKeyDown}
                    onPaste={onPaste}
                    onBlur={() => {
                        add(text);
                        onBlur?.();
                    }}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
            </InputGroup>
            {suggestionsId && (
                <datalist id={suggestionsId}>
                    {offered.map((suggestion) => (
                        <option key={suggestion} value={suggestion} />
                    ))}
                </datalist>
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}
