import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxCollection,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxGroup,
    ComboboxInput,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxValue,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import {
    Select as SelectRoot,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, OptionLabels, Select, SelectOption } from '@/types';

/**
 * The props of a select beside the field contract: the resource's URL, under which a relationship select searches its
 * options and a dependent select loads them, the label of the record that a relationship select starts with, or the
 * options of the records that a `belongs_to_many` select starts with, which the edit page preloads, the value of the
 * field that a dependent select's options depend on, or a list of the values of the fields its `optionsFrom` names,
 * and the route key of the record being edited, which a relationship select that ignores it sends with its searches.
 */
type Props = FieldProps<Select> & {
    optionsUrl: string;
    optionLabel?: OptionLabels[string];
    parentValue?: FormDataConvertible;
    recordKey?: string;
};

/** Options shown under a heading, or without one when `label` is empty, as the combobox groups its items. */
type Group = { label: string; items: SelectOption[] };

/** What every kind of select renders with. */
type Choice = {
    name: string;
    id: string;
    /** Every option, in the order shown. */
    options: SelectOption[];
    /** The options by heading, when some have one. */
    groups: Group[] | null;
    /** Whether an option is shown but can't be chosen, given the current choices. */
    isDisabled: (value: string, chosen: string[]) => boolean;
    required: boolean;
    clearable: boolean;
    disabled: boolean;
    placeholder?: string;
    invalid: boolean;
    describedBy?: string;
    onBlur?: () => void;
};

/**
 * A select whose value is the chosen option's, or `null` for no choice. A multiple select's value is a list, so
 * that clearing it writes `[]`. A select whose options depend on other fields loads them for those fields' values.
 */
export function SelectField(props: Props) {
    const { component, value, onBlur, id, ariaDescribedBy, error, disabled, optionLabel, parentValue } = props;
    const { name, required, placeholder, helperText, searchable, multiple, relationship, optionsFrom, boolean } =
        component;
    const url = `${props.optionsUrl}/fields/${encodeURIComponent(name)}/options`;
    // A boolean select sends `true` and `false` rather than their keys.
    const onChange = (next: FormDataConvertible) =>
        props.onChange(boolean && typeof next === 'string' ? next === 'true' : next);
    const dependent = useDependentOptions(
        optionsFrom ? url : null,
        typeof optionsFrom === 'string' ? toKey(parentValue) : toKeys(parentValue),
        value,
        onChange,
    );
    const t = useTranslator();
    const ungrouped: SelectOption[] = boolean
        ? [
              { value: 'true', label: t('values.true') },
              { value: 'false', label: t('values.false') },
          ]
        : (dependent?.options ?? component.options ?? []);
    const optionGroups = component.optionGroups ?? [];
    const disabledOptions = component.disabledOptions ?? [];
    const maxItems = component.maxItems ?? null;
    const choice: Choice = {
        name,
        id,
        options: [...ungrouped, ...optionGroups.flatMap((group) => group.options)],
        groups:
            optionGroups.length === 0
                ? null
                : [
                      ...(ungrouped.length > 0 ? [{ label: '', items: ungrouped }] : []),
                      ...optionGroups.map((group) => ({ label: group.label, items: group.options })),
                  ],
        // A multiple select offers no more options once it holds `maxItems`.
        isDisabled: (key, chosen) =>
            disabledOptions.includes(key) || (maxItems !== null && chosen.length >= maxItems && !chosen.includes(key)),
        required,
        clearable: !!component.nullable && !required,
        disabled: disabled || !!dependent?.loading,
        placeholder: placeholder ?? undefined,
        invalid: !!error,
        describedBy: ariaDescribedBy,
        onBlur,
    };
    // Until its options first load, a dependent select shows no choice rather than the bare value.
    const shown = dependent && !dependent.loaded ? null : value;
    const single = { choice, value: toKey(shown), onChange: (key: string | null) => onChange(key) };
    const list = { choice, value: toList(shown), onChange: (keys: string[]) => onChange(keys) };
    const related: Related = {
        url,
        preload: !!relationship?.preload,
        params: relationship?.ignoreRecord && props.recordKey !== undefined ? { record: props.recordKey } : {},
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {relationship && multiple ? (
                <RelationshipMultiple
                    {...list}
                    labels={Array.isArray(optionLabel) ? optionLabel : []}
                    related={related}
                />
            ) : relationship ? (
                <RelationshipSingle
                    {...single}
                    label={typeof optionLabel === 'string' ? optionLabel : undefined}
                    related={related}
                />
            ) : multiple ? (
                searchable ? (
                    <SearchableMultiple {...list} />
                ) : (
                    <PlainMultiple {...list} />
                )
            ) : searchable ? (
                <SearchableSingle {...single} />
            ) : (
                <PlainSingle {...single} />
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            {dependent?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** How long a dependent select waits for its parents' values to settle before it loads the options. */
const DEBOUNCE_MS = 250;

type DependentOptions = { options: SelectOption[]; loading: boolean; loaded: boolean; failed: boolean };

/**
 * The options of a dependent select, from the field-options endpoint at `url` for the value of its parent, which it
 * sends as `?parent=3`, or for the values of its parents, which it sends as `?parent[]=3&parent[]=en`: at once for the
 * values the form starts with, and a moment after a parent changes, which drops the choices that the new options don't
 * include. While a parent has no value, `parents` is `null` and there are no options. `null` for a select whose
 * options don't depend on a field.
 */
function useDependentOptions(
    url: string | null,
    parents: string | string[] | null,
    value: FormDataConvertible,
    onChange: (value: FormDataConvertible) => void,
): DependentOptions | null {
    // The parents' values as one string, so that the effect runs again only when one of them changes.
    const parent = parents === null ? null : JSON.stringify(parents);
    const [state, setState] = useState<DependentOptions>({
        options: [],
        loading: parent !== null,
        loaded: parent === null,
        failed: false,
    });
    // The choice the form starts with stands until a parent changes, as the server keeps it alongside its parents.
    const initial = useRef(parent);
    const changed = useRef(false);
    const latest = useRef({ value, onChange });
    useEffect(() => {
        latest.current = { value, onChange };
    });

    useEffect(() => {
        if (url === null) return;
        changed.current ||= parent !== initial.current;
        const settle = (options: SelectOption[], failed = false) => {
            setState({ options, loading: false, loaded: true, failed });
            if (!changed.current || failed) return;
            const kept = offered(latest.current.value, options);
            if (kept !== latest.current.value) latest.current.onChange(kept);
        };
        if (parent === null) {
            settle([]);
            return;
        }
        setState((state) => ({ ...state, loading: true }));
        const controller = new AbortController();
        const timer = setTimeout(
            async () => {
                try {
                    // Inertia's client, which sends the XSRF token and runs the app's request handlers.
                    const response = await http.getClient().request({
                        method: 'get',
                        url,
                        params: { parent: JSON.parse(parent) as string | string[] },
                        headers: { Accept: 'application/json' },
                        signal: controller.signal,
                    });
                    settle(JSON.parse(response.data) as SelectOption[]);
                } catch {
                    if (!controller.signal.aborted) settle([], true);
                }
            },
            changed.current ? DEBOUNCE_MS : 0,
        );
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [url, parent]);

    return url === null ? null : state;
}

/** The choices of `value` among `options`: the value itself when it chooses none other, or else without the others. */
function offered(value: FormDataConvertible, options: SelectOption[]): FormDataConvertible {
    const isOffered = (key: string) => options.some((option) => option.value === key);
    if (Array.isArray(value)) {
        const kept = value.filter((key) => isOffered(String(key)));
        return kept.length === value.length ? value : kept;
    }
    const key = toKey(value);
    return key === null || isOffered(key) ? value : null;
}

/** The option key of a value: its string, or `null` for none. */
export function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
}

/** The option keys of a list of values, or `null` when one of them has none. */
function toKeys(values: unknown): string[] | null {
    const keys = Array.isArray(values) ? values.map(toKey) : [];
    return keys.length > 0 && keys.every((key) => key !== null) ? (keys as string[]) : null;
}

function toList(value: unknown) {
    return Array.isArray(value) ? value.map(String) : [];
}

function find(options: SelectOption[], value: string | null) {
    return options.find((option) => option.value === value) ?? null;
}

const optionProps = {
    itemToStringLabel: (option: SelectOption) => option.label,
    itemToStringValue: (option: SelectOption) => option.value,
    isItemEqualToValue: (option: SelectOption, value: SelectOption) => option.value === value.value,
};

type SingleProps = { choice: Choice; value: string | null; onChange: (key: string | null) => void };

type ListProps = { choice: Choice; value: string[]; onChange: (keys: string[]) => void };

function PlainSingle({ choice, value, onChange }: SingleProps) {
    const items: { value: string | null; label: string }[] = choice.options;
    // Without a value-less item, a chosen option couldn't be cleared from the select itself.
    const none = { value: null, label: choice.placeholder ?? '—' };
    const all = choice.clearable ? [none, ...items] : items;

    return (
        <SelectRoot
            name={choice.name}
            items={all}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <Trigger choice={choice}>
                <SelectValue placeholder={choice.placeholder} />
            </Trigger>
            <SelectContent>
                {choice.clearable && (
                    <SelectItem value={null}>
                        <span className="text-muted-foreground">{none.label}</span>
                    </SelectItem>
                )}
                <SelectOptions choice={choice} chosen={value === null ? [] : [value]} />
            </SelectContent>
        </SelectRoot>
    );
}

function PlainMultiple({ choice, value, onChange }: ListProps) {
    return (
        <SelectRoot
            multiple
            name={choice.name}
            items={choice.options}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <Trigger choice={choice}>
                <SelectValue>
                    {(chosen: string[]) =>
                        chosen.length > 0 ? (
                            chosen.map((key) => find(choice.options, key)?.label ?? key).join(', ')
                        ) : (
                            <span className="text-muted-foreground">{choice.placeholder}</span>
                        )
                    }
                </SelectValue>
            </Trigger>
            <SelectContent>
                <SelectOptions choice={choice} chosen={value} />
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value, onChange }: SingleProps) {
    return (
        <Combobox
            {...optionProps}
            items={choice.groups ?? choice.options}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={find(choice.options, value)}
            onValueChange={(option) => onChange(option?.value ?? null)}
        >
            <SearchInput choice={choice} />
            <Options choice={choice} chosen={value === null ? [] : [value]} />
        </Combobox>
    );
}

function SearchableMultiple({ choice, value, onChange }: ListProps) {
    const t = useTranslator();
    const anchor = useComboboxAnchor();

    return (
        <Combobox
            {...optionProps}
            multiple
            items={choice.groups ?? choice.options}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value.flatMap((key) => find(choice.options, key) ?? [])}
            onValueChange={(options) => onChange(options.map((option) => option.value))}
        >
            <ComboboxChips ref={anchor}>
                <ComboboxValue>
                    {(chosen: SelectOption[]) =>
                        chosen.map((option) => (
                            <ComboboxChip
                                key={option.value}
                                removeLabel={t('forms.fields.select.remove', { label: option.label })}
                            >
                                {option.label}
                            </ComboboxChip>
                        ))
                    }
                </ComboboxValue>
                <ComboboxChipsInput
                    id={choice.id}
                    disabled={choice.disabled}
                    onBlur={choice.onBlur}
                    aria-invalid={choice.invalid}
                    aria-describedby={choice.describedBy}
                    placeholder={choice.placeholder}
                    className="bg-transparent placeholder:text-muted-foreground"
                />
            </ComboboxChips>
            <Options choice={choice} chosen={value} anchor={anchor} />
        </Combobox>
    );
}

/** What a relationship select searches: its field-options endpoint, whether it loads as it shows, and what it sends. */
type Related = { url: string; preload: boolean; params: Record<string, string> };

/**
 * A combobox over a related model's records, searched on the server as the user types. It starts with
 * the chosen record, labelled by the preloaded label, and loads the first records when it opens.
 */
function RelationshipSingle({
    choice,
    value,
    onChange,
    label,
    related: search,
}: SingleProps & { label?: string; related: Related }) {
    const [initial] = useState(() => (value === null ? null : { value, label: label ?? value }));
    // The chosen record keeps its label while the options show the results of another search.
    const [chosen, setChosen] = useState(initial);
    const related = useRelatedSearch(search, initial ? [initial] : []);
    const t = useTranslator();

    return (
        <Combobox
            {...optionProps}
            items={related.options}
            filter={null}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={
                value === null
                    ? null
                    : ([chosen, initial].find((option) => option?.value === value) ?? { value, label: value })
            }
            onValueChange={(option) => {
                setChosen(option);
                onChange(option?.value ?? null);
            }}
            onOpenChange={related.onOpenChange}
            onInputValueChange={related.onInputValueChange}
        >
            <SearchInput choice={choice} placeholder={choice.placeholder ?? t('forms.fields.select.search')} />
            <Options choice={choice} chosen={value === null ? [] : [value]} empty={related.empty} />
        </Combobox>
    );
}

/**
 * The chips of the records of a related model that a `belongs_to_many` select links, over a combobox that searches
 * them on the server as the user types. The chips start labelled by the preloaded labels.
 */
function RelationshipMultiple({
    choice,
    value,
    onChange,
    labels,
    related: search,
}: ListProps & { labels: SelectOption[]; related: Related }) {
    // The chosen records keep their labels while the options show the results of another search.
    const [known, setKnown] = useState(labels);
    const related = useRelatedSearch(search, []);
    const t = useTranslator();
    const anchor = useComboboxAnchor();
    const option = (key: string) =>
        known.find((option) => option.value === key) ?? find(related.options, key) ?? { value: key, label: key };

    return (
        <Combobox
            {...optionProps}
            multiple
            items={related.options}
            filter={null}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value.map(option)}
            onValueChange={(chosen) => {
                setKnown((known) => [...known, ...chosen.filter((option) => !find(known, option.value))]);
                onChange(chosen.map((option) => option.value));
            }}
            onOpenChange={related.onOpenChange}
            onInputValueChange={related.onInputValueChange}
        >
            <ComboboxChips ref={anchor}>
                <ComboboxValue>
                    {(chosen: SelectOption[]) =>
                        chosen.map((option) => (
                            <ComboboxChip
                                key={option.value}
                                removeLabel={t('forms.fields.select.remove', { label: option.label })}
                            >
                                {option.label}
                            </ComboboxChip>
                        ))
                    }
                </ComboboxValue>
                <ComboboxChipsInput
                    id={choice.id}
                    disabled={choice.disabled}
                    onBlur={choice.onBlur}
                    aria-invalid={choice.invalid}
                    aria-describedby={choice.describedBy}
                    placeholder={choice.placeholder ?? t('forms.fields.select.search')}
                    className="bg-transparent placeholder:text-muted-foreground"
                />
            </ComboboxChips>
            <Options choice={choice} chosen={value} anchor={anchor} empty={related.empty} />
        </Combobox>
    );
}

/**
 * The options of a relationship's combobox: `initial` until it first opens, or with `preload` until it shows, which
 * loads the first records from its field-options endpoint, and then the records that the typed search finds.
 */
function useRelatedSearch({ url, preload, params }: Related, initial: SelectOption[]) {
    const [options, setOptions] = useState(initial);
    const [loading, setLoading] = useState(false);
    const [failed, setFailed] = useState(false);
    const [search, setSearch] = useState<string | null>(preload ? '' : null);
    const t = useTranslator();
    // The params as text, so that the search runs again only when they change.
    const sent = JSON.stringify(params);

    useEffect(() => {
        if (search === null) return;
        const controller = new AbortController();
        const timer = setTimeout(async () => {
            setLoading(true);
            try {
                // Inertia's client, which sends the XSRF token and runs the app's request handlers.
                const response = await http.getClient().request({
                    method: 'get',
                    url,
                    params: { ...(JSON.parse(sent) as Record<string, string>), ...(search === '' ? {} : { search }) },
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                setOptions(JSON.parse(response.data) as SelectOption[]);
                setFailed(false);
            } catch {
                if (!controller.signal.aborted) setFailed(true);
            } finally {
                if (!controller.signal.aborted) setLoading(false);
            }
        }, 200);
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [search, url, sent]);

    return {
        options,
        empty: loading ? t('forms.fields.select.searching') : failed ? t('forms.fields.select.failed') : undefined,
        onOpenChange: (open: boolean) => {
            if (open && search === null) setSearch('');
        },
        onInputValueChange: (text: string, details: { reason: string }) => {
            if (details.reason === 'input-change' || details.reason === 'input-clear') setSearch(text);
        },
    };
}

function Trigger({ choice, children }: { choice: Choice; children: ReactNode }) {
    return (
        <SelectTrigger
            id={choice.id}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            className="w-full"
        >
            {children}
        </SelectTrigger>
    );
}

function SearchInput({ choice, placeholder = choice.placeholder }: { choice: Choice; placeholder?: string }) {
    return (
        <ComboboxInput
            id={choice.id}
            disabled={choice.disabled}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            placeholder={placeholder}
            showClear={choice.clearable}
            className="w-full"
        />
    );
}

/** The items of a plain select's options, under their headings when they have some. */
function SelectOptions({ choice, chosen }: { choice: Choice; chosen: string[] }) {
    const item = (option: SelectOption) => (
        <SelectItem key={option.value} value={option.value} disabled={choice.isDisabled(option.value, chosen)}>
            {option.label}
        </SelectItem>
    );
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.map((group) =>
        group.label === '' ? (
            group.items.map(item)
        ) : (
            <SelectGroup key={group.label}>
                <SelectLabel>{group.label}</SelectLabel>
                {group.items.map(item)}
            </SelectGroup>
        ),
    );
}

function Options({
    choice,
    chosen,
    anchor,
    empty,
}: {
    choice: Choice;
    chosen: string[];
    anchor?: RefObject<HTMLDivElement | null>;
    empty?: string;
}) {
    const t = useTranslator();
    const item = (option: SelectOption) => (
        <ComboboxItem key={option.value} value={option} disabled={choice.isDisabled(option.value, chosen)}>
            {option.label}
        </ComboboxItem>
    );
    return (
        <ComboboxContent anchor={anchor}>
            <ComboboxEmpty>{empty ?? t('forms.fields.select.empty')}</ComboboxEmpty>
            <ComboboxList>
                {choice.groups === null
                    ? item
                    : (group: Group) => (
                          <ComboboxGroup key={group.label} items={group.items}>
                              {group.label !== '' && <ComboboxLabel>{group.label}</ComboboxLabel>}
                              <ComboboxCollection>{item}</ComboboxCollection>
                          </ComboboxGroup>
                      )}
            </ComboboxList>
        </ComboboxContent>
    );
}
