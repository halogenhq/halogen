import { errorId, type FieldProps, type OptionLabels, type Select, type SelectOption } from '@halogenhq/core';
import { codeName, codeOptions } from '@halogenhq/core/codes';
import type { FormDataConvertible } from '@inertiajs/core';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { SelectClear } from '@ui-sdk/react/select';
import { useEffect, useEffectEvent, useMemo, useRef, useState } from 'react';
import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
import {
    Affixes,
    Chips,
    ClearButton,
    isLocked,
    listData,
    Options,
    SearchInput,
    SelectOptions,
    Trigger,
    useSelectedLabel,
} from '@/components/fields/select-parts';
import { type Related, RelationshipMultiple, RelationshipSingle } from '@/components/fields/select-relationship';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectValue } from '@/components/ui/select';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { getJson } from '@/lib/http';
import { useLanguage, useTranslator } from '@/lib/i18n';

// `optionsUrl` is the URL of the form's owner, such as a resource or an action, under which a relationship or dependent
// select loads its options. `optionLabel` names the records that the value starts with, which the edit page preloads.
// `parentValue` is the value that a dependent select's options depend on, or the list of those that its `optionsFrom`
// names, and `parentLabel` the first of those fields' label. `recordKey` goes with the searches of a relationship select
// that ignores the record being edited.
type Props = FieldProps<Select> & {
    // The field's path in the form's schema, which its option searches name it by: its name, or in a list's items, a
    // path such as `sections.story.post_id`, which every item shares.
    path?: string;
    optionsUrl: string;
    optionLabel?: OptionLabels[string];
    parentValue?: FormDataConvertible;
    parentLabel?: string;
    recordKey?: string;
};

// `label` is empty for options without a heading, which a line sets apart from a group before them.
export type Group = { label: string; items: SelectOption[] };

// The field's own, or else the catalog's.
type Messages = {
    loading: string;
    failed: string;
    empty: string;
};

export type Choice = {
    name: string;
    id: string;
    // In the order shown.
    options: SelectOption[];
    // When some options have a heading.
    groups: Group[] | null;
    // Whose values are codes, such as a country's, which a search finds too.
    codes: boolean;
    // A chosen value's, which may be one that the options leave out.
    label: (key: string) => string;
    // They show but can't be chosen.
    disabledOptions: string[];
    // What a multiple select holds at most.
    maxItems: number | null;
    // The user orders the choices.
    reorderable: boolean;
    required: boolean;
    clearable: boolean;
    disabled: boolean;
    readOnly: boolean;
    placeholder: string;
    // Disabled until the field that it depends on has a value, which its placeholder asks for.
    waiting?: boolean;
    invalid: boolean;
    describedBy?: string;
    // The label that its control draws, in a row of filters.
    labelInside?: string;
    onBlur?: () => void;
    messages: Messages;
    // When the field sets one.
    side?: 'top' | 'bottom';
};

// `null` stands for no choice, and a multiple select writes `[]` once it is cleared.
export function SelectField(props: Props) {
    const { component, value, onBlur, id, ariaDescribedBy, error, disabled, optionLabel, parentValue, parentLabel } =
        props;
    const { name, required, placeholder, searchable, multiple, relationship, optionsFrom, boolean } = component;
    const { optionsSource } = component;
    // A relationship select's records, and a search-results select's options, come from the server as the user types.
    const remote = !!relationship || !!component.searchResults;
    const field = encodeURIComponent(props.path ?? name);
    const url = `${props.optionsUrl}/fields/${field}/options`;
    // A boolean select sends `true` and `false` rather than their keys.
    const onChange = (next: FormDataConvertible) =>
        props.onChange(boolean && typeof next === 'string' ? next === 'true' : next);
    const parents = typeof optionsFrom === 'string' ? toKey(parentValue) : toKeys(parentValue);
    const dependent = useDependentOptions(optionsFrom && !remote ? url : null, parents, value, onChange);
    // A search for the options of other fields' values has nothing to find while one of them has none.
    const searchesNothing = remote && !!optionsFrom && parents === null;
    const t = useTranslator();
    const language = useLanguage();
    const codes = useMemo(() => optionsSource && codeOptions(optionsSource, language), [optionsSource, language]);
    const ungrouped: SelectOption[] = boolean
        ? [
              { value: 'true', label: t('values.true') },
              { value: 'false', label: t('values.false') },
          ]
        : (dependent?.options ?? codes?.preferred ?? component.options ?? []);
    const optionGroups = codes ? [{ label: '', options: codes.others }] : (component.optionGroups ?? []);
    const options = [...ungrouped, ...optionGroups.flatMap((group) => group.options)];
    // Chips take the start of their box, and a prefix the place before it.
    const hasAffixes = !!(component.prefix || component.prefixIcon || component.suffix || component.suffixIcon);
    const hasChips = !!multiple && (remote || !!searchable || !!component.reorderable);
    const labelInside = useLabelInside(component) && !hasAffixes && !hasChips;
    const choice: Choice = {
        name,
        id,
        options,
        groups:
            optionGroups.length === 0
                ? null
                : [
                      ...(ungrouped.length > 0 ? [{ label: '', items: ungrouped }] : []),
                      ...optionGroups.map((group) => ({ label: group.label, items: group.options })),
                  ],
        codes: !!codes,
        label: (key) => {
            const option = options.find((option) => option.value === key);
            return (
                option?.label ??
                (optionsSource ? codeName(optionsSource.kind, key, language, optionsSource.codes) : key)
            );
        },
        disabledOptions: component.disabledOptions ?? [],
        maxItems: component.maxItems ?? null,
        reorderable: !!component.reorderable && !relationship,
        required,
        clearable: !!component.nullable && !required && !component.withoutSelectablePlaceholder,
        disabled: disabled || !!dependent?.loading || searchesNothing,
        readOnly: !!component.readOnly,
        placeholder:
            searchesNothing && !disabled && parentLabel
                ? t('forms.fields.select.waiting', { label: parentLabel })
                : (placeholder ?? (disabled || component.readOnly ? '—' : t('forms.fields.select.placeholder'))),
        waiting: searchesNothing && !disabled && !!parentLabel,
        invalid: !!error,
        describedBy: ariaDescribedBy,
        labelInside: labelInside ? component.label : undefined,
        onBlur,
        messages: {
            loading: t('forms.fields.select.searching'),
            failed: t('forms.fields.select.failed'),
            empty: component.emptyMessage ?? t('forms.fields.select.empty'),
        },
        side: component.position ?? undefined,
    };
    // Until its options first load, a dependent select shows no choice rather than the bare value.
    const shown = dependent && !dependent.loaded ? null : value;
    const single = { choice, value: toKey(shown), onChange: (key: string | null) => onChange(key) };
    const list = { choice, value: toList(shown), onChange: (keys: string[]) => onChange(keys) };
    // A polymorphic relation's record select opens the modals of the type that its type field holds.
    const kind = component.typeModals && typeof parents === 'string' ? parents : null;
    const modals = component.typeModals ? (kind === null ? undefined : component.typeModals[kind]) : component;
    const related: Related = {
        url,
        preload: !!relationship?.preload,
        params: {
            ...(relationship?.ignoreRecord && props.recordKey !== undefined ? { record: props.recordKey } : {}),
            ...(remote && optionsFrom && parents !== null ? { parent: parents } : {}),
        },
        debounce: component.searchDebounce ?? undefined,
        optionForm: {
            url: `${props.optionsUrl}/fields/${field}/option-form`,
            query: kind === null ? '' : `?${new URLSearchParams({ parent: kind }).toString()}`,
            create: !!modals?.createOptionForm && !disabled && !component.readOnly,
            edit: !!modals?.editOptionForm && !disabled && !component.readOnly,
            label: component.label,
            titleAttribute: relationship?.titleAttribute,
        },
        table: {
            url: `${props.optionsUrl}/fields/${field}/table`,
            show: !!modals?.tableSelect && !disabled && !component.readOnly,
            label: component.label,
        },
    };

    // The options that were found and the labels that they gave are of the values that they were searched for.
    const search = JSON.stringify(related.params);

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            {!labelInside && <FieldHeading component={component} id={id} />}
            <Affixes component={component}>
                {remote && multiple ? (
                    <RelationshipMultiple
                        key={search}
                        {...list}
                        labels={Array.isArray(optionLabel) ? optionLabel : []}
                        related={related}
                    />
                ) : remote ? (
                    <RelationshipSingle
                        key={search}
                        {...single}
                        label={typeof optionLabel === 'string' ? optionLabel : undefined}
                        related={related}
                    />
                ) : multiple ? (
                    // Its chips are what the user orders, which a select without a search doesn't draw.
                    searchable || choice.reorderable ? (
                        <SearchableMultiple {...list} />
                    ) : (
                        <PlainMultiple {...list} />
                    )
                ) : searchable ? (
                    <SearchableSingle {...single} />
                ) : (
                    <PlainSingle {...single} />
                )}
            </Affixes>
            <FieldHelperText component={component} id={id} value={value} />
            {dependent?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

// How long a dependent select waits for its parents' values to settle.
export const DEBOUNCE_MS = 250;

type DependentOptions = { options: SelectOption[]; loading: boolean; loaded: boolean; failed: boolean };

// Sends one parent's value as `?parent=3`, and several as `?parent[]=3&parent[]=en`: at once for the values the form
// starts with, and once a parent's changes pause, which drops the choices that the new options don't include. `parents`
// is `null` while a parent has no value. The result is `null` for a select whose options don't depend on a field.
function useDependentOptions(
    url: string | null,
    parents: string | string[] | null,
    value: FormDataConvertible,
    onChange: (value: FormDataConvertible) => void,
): DependentOptions | null {
    // The parents' values as the query that the options load for, empty while one has no value.
    const parent = parents === null ? '' : JSON.stringify(parents);
    const found = useAsyncOptions<SelectOption>(
        (query, { signal }) =>
            url === null
                ? Promise.resolve([])
                : getJson<SelectOption[]>(url, { params: { parent: JSON.parse(query) as string | string[] }, signal }),
        // An empty query, as while a parent has no value, clears the options at once and loads nothing.
        { debounce: DEBOUNCE_MS, query: parent, immediate: url !== null && parent !== '', minLength: 1 },
    );
    // The choice the form starts with stands until a parent changes, as the server keeps it alongside its parents.
    const initial = useRef(parent);
    const changed = useRef(false);
    const [loaded, setLoaded] = useState(false);
    const { items, status, setQuery } = found;
    useEffect(() => {
        if (url === null || (parent === initial.current && !changed.current)) return;
        changed.current = true;
        setQuery(parent);
    }, [url, parent, setQuery]);
    const dropOthers = useEffectEvent(() => {
        const kept = offered(value, items);
        if (kept !== value) onChange(kept);
    });
    // The options of the parents that the form holds have come, or failed to.
    const settled = status !== 'loading' && found.query === parent;
    useEffect(() => {
        if (!settled) return;
        setLoaded(true);
        if (changed.current && status !== 'error') dropOthers();
    }, [settled, status, items]);

    if (url === null) return null;
    const failed = status === 'error';
    // A failed load keeps the items of the parents before, which these don't offer.
    return { options: failed ? [] : items, loading: status === 'loading', loaded, failed };
}

// The value itself when every choice is among the options, or else without the others.
function offered(value: FormDataConvertible, options: SelectOption[]): FormDataConvertible {
    const isOffered = (key: string) => options.some((option) => option.value === key);
    if (Array.isArray(value)) {
        const kept = value.filter((key) => isOffered(String(key)));
        return kept.length === value.length ? value : kept;
    }
    const key = toKey(value);
    return key === null || isOffered(key) ? value : null;
}

export function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
}

// `null` when one of the values has no key.
export function toKeys(values: unknown): string[] | null {
    const keys = Array.isArray(values) ? values.map(toKey) : [];
    return keys.length > 0 && keys.every((key) => key !== null) ? (keys as string[]) : null;
}

export function toList(value: unknown) {
    return Array.isArray(value) ? value.map(String) : [];
}

export type SingleProps = { choice: Choice; value: string | null; onChange: (key: string | null) => void };

export type ListProps = { choice: Choice; value: string[]; onChange: (keys: string[]) => void };

// A nullable column's select clears with the button between its value and its chevron, which UI SDK keeps beside the
// trigger, since a button can't hold another. Like the plain multiple select, it keeps the focus on its trigger while
// its list is open, as WAI-ARIA's select-only combobox does, with `virtualFocus`.
function PlainSingle({ choice, value, onChange }: SingleProps) {
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const clears = choice.clearable && !isLocked(choice);

    return (
        <SelectRoot
            virtualFocus
            name={choice.name}
            items={listData(choice, isDisabled)}
            itemToLabel={choice.label}
            placeholder={choice.placeholder}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <div data-slot="select" className="relative @md:max-w-80">
                <Trigger choice={choice}>
                    <ChosenValue choice={choice} className={clears && value !== null ? 'pe-8' : undefined} />
                </Trigger>
                {clears && <SelectClear render={<ClearButton />} />}
            </div>
            <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
                <SelectOptions choice={choice} isDisabled={isDisabled} />
            </SelectContent>
        </SelectRoot>
    );
}

// The server that renders the page may name a code otherwise than the browser.
function ChosenValue({ choice, className }: { choice: Choice; className?: string }) {
    return (
        <SelectValue className={className}>
            {(state) => (
                <span className="truncate" suppressHydrationWarning={choice.codes}>
                    {state.placeholder ? choice.placeholder : state.label}
                </span>
            )}
        </SelectValue>
    );
}

function PlainMultiple({ choice, value, onChange }: ListProps) {
    // A multiple select offers no more options once it holds `maxItems`.
    const isDisabled = (key: string) =>
        choice.disabledOptions.includes(key) ||
        (choice.maxItems !== null && value.length >= choice.maxItems && !value.includes(key));

    return (
        <SelectRoot
            multiple
            virtualFocus
            name={choice.name}
            items={listData(choice, isDisabled)}
            itemToLabel={choice.label}
            placeholder={choice.placeholder}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <Trigger choice={choice}>
                <ChosenValue choice={choice} />
            </Trigger>
            <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
                <SelectOptions choice={choice} isDisabled={isDisabled} />
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value, onChange }: SingleProps) {
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const { input, ...selected } = useSelectedLabel();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    return (
        <Combobox
            {...selected}
            announcement={announcement}
            items={listData(choice, isDisabled)}
            itemToLabel={choice.label}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <SearchInput ref={input} anchor={anchor} choice={choice} />
            <Options choice={choice} options={choice.options} isDisabled={isDisabled} anchor={anchor} />
        </Combobox>
    );
}

function SearchableMultiple({ choice, value, onChange }: ListProps) {
    const anchor = useComboboxAnchor();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const announcement = useListAnnouncement();

    return (
        <Combobox
            multiple
            announcement={announcement}
            items={listData(choice, isDisabled)}
            itemToLabel={choice.label}
            maxSelected={choice.maxItems ?? undefined}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <Chips
                choice={choice}
                anchor={anchor}
                label={choice.label}
                placeholder={choice.placeholder}
                onReorder={choice.reorderable ? onChange : undefined}
            />
            <Options choice={choice} options={choice.options} isDisabled={isDisabled} anchor={anchor} />
        </Combobox>
    );
}
