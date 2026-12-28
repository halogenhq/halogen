import {
    isBlankText,
    isComposing,
    colorClass,
    fieldUrl,
    type FieldProps,
    type SplitKey,
    type TagsInput,
} from '@halogenhq/core';
import { suggestedTags, typedTags } from '@halogenhq/core/tags';
import { announce } from '@ui-sdk/core';
import type { ComboboxQueryChangeReason, ListAnnouncement } from '@ui-sdk/react/combobox';
import { useState, type KeyboardEvent } from 'react';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import { CHIPS_BOX, ValueChips } from '@/components/fields/value-chips';
import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
import {
    Combobox,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxItem,
    ComboboxList,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The list closes as the person moves on from the input, which keeps the text they typed.
const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);

type Props = FieldProps<TagsInput> & { optionsUrl: string; path: string; recordKey?: string };

export function TagsInputField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, placeholder, separator, readOnly, tagPrefix, tagSuffix, splitKeys, maxItems, withoutNewTags } =
        component;
    const { searchResults } = component;
    const t = useTranslator();
    const results = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const tags = Array.isArray(value) ? value.map(String) : [];
    const [query, setQuery] = useState('');
    const editable = !disabled && !readOnly;
    const found = useRelatedSearch(
        {
            url: fieldUrl(props.optionsUrl, props.path, 'options', props.recordKey),
            preload: false,
            params: {},
            debounce: component.searchDebounce ?? undefined,
        },
        [],
    );
    const suggested = suggestedTags(
        component,
        query,
        found.options.map((option) => option.value),
    );
    const write = (text: string, composing?: boolean) => {
        setQuery(text);
        if (searchResults && text !== query) found.search(text, { composing });
    };

    // A list without a match refuses nothing where the user may add a tag of their own.
    const announcement = (change: ListAnnouncement) => {
        const isHeard = withoutNewTags || change.type === 'removed' || change.loading || change.count > 0;
        return isHeard ? results(change) : '';
    };

    // Says which tags came, since the list has nothing to say about a tag that it doesn't offer.
    const take = (next: string[]) => {
        const added = next.filter((tag) => !tags.includes(tag));
        if (added.length > 0) announce(t('controls.added', { label: added.join(', ') }));
        onChange(next);
    };

    // Returns what the input takes no tag of, which stays in it until the person moves on.
    const add = (typed: string) => {
        const { added, unknown } = typedTags(component, typed, tags, suggested);
        if (added.length > 0) take([...tags, ...added]);
        return unknown;
    };
    const split = (event: KeyboardEvent<HTMLInputElement>) => {
        if (isComposing(event.nativeEvent) || !splitKeys?.includes(event.key as SplitKey)) return;
        const isTab = event.key === 'Tab';
        if (isTab && isBlankText(query)) return;
        const unknown = add(query);
        if (isTab && unknown.length > 0) return;
        event.preventDefault();
        write(unknown.join(separator ?? ''));
    };

    return (
        <>
            <Combobox
                multiple
                allowCustomValue={!withoutNewTags}
                {...(searchResults && {
                    filter: false,
                    status: found.props.status,
                    onOpenChange: found.props.onOpenChange,
                })}
                announcement={announcement}
                name={name}
                value={tags}
                onValueChange={(next) => {
                    if (maxItems == null || next.length <= maxItems) take(next);
                }}
                query={query}
                onQueryChange={(typed, details) => {
                    if (LEAVING.has(details.reason)) {
                        add(query);
                        return write('');
                    }
                    const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
                    if (!separator || end < 0) return write(typed, details.composing);
                    write([...add(typed.slice(0, end)), typed.slice(end + separator.length)].join(separator));
                }}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
            >
                <ComboboxChips ref={anchor} className={cn(CHIPS_BOX, disabled && 'opacity-50')}>
                    <ValueChips
                        nameOf={(tag) => tag}
                        removeLabel={editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined}
                        onReorder={editable && component.reorderable ? onChange : undefined}
                        buttons={!component.withoutReorderingButtons}
                        className={component.color ? colorClass(component.color, 'subtle') : undefined}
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
                <ComboboxContent
                    anchor={anchor}
                    className={withoutNewTags ? undefined : 'not-has-[[role=option]:not([hidden])]:hidden'}
                >
                    {withoutNewTags && (
                        <ComboboxEmpty>
                            {(state) =>
                                state.loading
                                    ? t('forms.fields.select.searching')
                                    : found.failed
                                      ? t('forms.fields.select.failed')
                                      : (component.emptyMessage ?? t('forms.fields.select.empty'))
                            }
                        </ComboboxEmpty>
                    )}
                    <ComboboxList>
                        {suggested.map((suggestion) => (
                            <ComboboxItem key={suggestion} value={suggestion}>
                                {suggestion}
                            </ComboboxItem>
                        ))}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </>
    );
}
