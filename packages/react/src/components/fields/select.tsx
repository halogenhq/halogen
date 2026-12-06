import {
    descriptionId,
    errorId,
    type FieldProps,
    type OptionLabels,
    type Select,
    type SelectOption,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { useAsyncOptions } from '@ui-sdk/react/async-options';
import { SelectClear, type ListData } from '@ui-sdk/react/select';
import { XIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { Button } from '@/components/ui/button';
import {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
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
import { useTranslator } from '@/lib/i18n';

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

/** Options shown under a heading, or without one when `label` is empty. */
type Group = { label: string; items: SelectOption[] };

/** What every kind of select renders with. */
type Choice = {
    name: string;
    id: string;
    /** Every option, in the order shown. */
    options: SelectOption[];
    /** The options by heading, when some have one. */
    groups: Group[] | null;
    /** The options that are shown but can't be chosen. */
    disabledOptions: string[];
    /** How many options a multiple select holds at most. */
    maxItems: number | null;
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
        disabledOptions: component.disabledOptions ?? [],
        maxItems: component.maxItems ?? null,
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

/** The label of the option `key` among `options`, or the key itself when none has it. */
function labelOf(options: SelectOption[], key: string) {
    return options.find((option) => option.value === key)?.label ?? key;
}

/**
 * The choice's options as UI SDK's list data, under their headings when they have some, each that can't be chosen
 * disabled, so that the list knows every label before it first opens.
 */
function listData(choice: Choice, isDisabled: (key: string) => boolean): ListData {
    const item = ({ value, label }: SelectOption) => ({ value, label, disabled: isDisabled(value) });
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.flatMap((group): ListData =>
        group.label === ''
            ? group.items.map(item)
            : [{ type: 'group' as const, label: group.label, items: group.items.map(item) }],
    );
}

type SingleProps = { choice: Choice; value: string | null; onChange: (key: string | null) => void };

type ListProps = { choice: Choice; value: string[]; onChange: (keys: string[]) => void };

/**
 * A select, which a nullable column clears with the button beside its value. Like the plain multiple select, it keeps
 * the focus on its trigger while its list is open, as WAI-ARIA's select-only combobox does, with `virtualFocus`.
 */
function PlainSingle({ choice, value, onChange }: SingleProps) {
    const t = useTranslator();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);

    return (
        <SelectRoot
            virtualFocus
            name={choice.name}
            items={listData(choice, isDisabled)}
            // A nullable column with no value reads as a dash, unless the field has a placeholder of its own.
            placeholder={choice.placeholder ?? (choice.clearable ? '—' : undefined)}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <div className="relative">
                <Trigger choice={choice} className={choice.clearable && value !== null ? 'pe-14' : undefined}>
                    <SelectValue />
                </Trigger>
                {choice.clearable && (
                    <SelectClear
                        aria-label={t('actions.clear')}
                        render={
                            <Button
                                variant="ghost"
                                size="icon-xs"
                                className="absolute end-8 top-1/2 -translate-y-1/2 text-muted-foreground"
                            />
                        }
                    >
                        <XIcon />
                    </SelectClear>
                )}
            </div>
            <SelectContent>
                <SelectOptions choice={choice} isDisabled={isDisabled} />
            </SelectContent>
        </SelectRoot>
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
            placeholder={choice.placeholder}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <Trigger choice={choice}>
                <SelectValue />
            </Trigger>
            <SelectContent>
                <SelectOptions choice={choice} isDisabled={isDisabled} />
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value, onChange }: SingleProps) {
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    return (
        <Combobox
            items={listData(choice, isDisabled)}
            itemToLabel={(key) => labelOf(choice.options, key)}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <SearchInput choice={choice} />
            <Options choice={choice} options={choice.options} isDisabled={isDisabled} />
        </Combobox>
    );
}

function SearchableMultiple({ choice, value, onChange }: ListProps) {
    const anchor = useComboboxAnchor();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const label = (key: string) => labelOf(choice.options, key);

    return (
        <Combobox
            multiple
            items={listData(choice, isDisabled)}
            itemToLabel={label}
            maxSelected={choice.maxItems ?? undefined}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={onChange}
        >
            <Chips choice={choice} anchor={anchor} label={label} placeholder={choice.placeholder} />
            <Options choice={choice} options={choice.options} isDisabled={isDisabled} anchor={anchor} />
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
    // The chosen record keeps its label while the options show the results of another search.
    const [known, setKnown] = useState<SelectOption[]>(() =>
        value === null ? [] : [{ value, label: label ?? value }],
    );
    const related = useRelatedSearch(search, known);
    const t = useTranslator();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);

    return (
        <Combobox
            {...related.props}
            itemToLabel={(key) => labelOf([...known, ...related.options], key)}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={(key) => {
                const option = related.options.find((option) => option.value === key);
                if (option) setKnown([option]);
                onChange(key);
            }}
        >
            <SearchInput choice={choice} placeholder={choice.placeholder ?? t('forms.fields.select.search')} />
            <Options choice={choice} options={related.options} isDisabled={isDisabled} failed={related.failed} />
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
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const label = (key: string) => labelOf([...known, ...related.options], key);

    return (
        <Combobox
            {...related.props}
            multiple
            itemToLabel={label}
            maxSelected={choice.maxItems ?? undefined}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={value}
            onValueChange={(keys) => {
                const added = related.options.filter(
                    (option) => keys.includes(option.value) && !known.some((other) => other.value === option.value),
                );
                if (added.length > 0) setKnown((known) => [...known, ...added]);
                onChange(keys);
            }}
        >
            <Chips
                choice={choice}
                anchor={anchor}
                label={label}
                placeholder={choice.placeholder ?? t('forms.fields.select.search')}
            />
            <Options
                choice={choice}
                options={related.options}
                isDisabled={isDisabled}
                anchor={anchor}
                failed={related.failed}
            />
        </Combobox>
    );
}

/**
 * The options of a relationship's combobox, through UI SDK's async options: `initial` until it first opens, or with
 * `preload` until it shows, which loads the first records from its field-options endpoint, and then the records that
 * the typed search finds. The server filters them, so the combobox keeps every one it gets.
 */
function useRelatedSearch({ url, preload, params }: Related, initial: SelectOption[]) {
    const [opened, setOpened] = useState(preload);
    const async = useAsyncOptions<SelectOption>(
        async (search, { signal }) => {
            // Inertia's client, which sends the XSRF token and runs the app's request handlers.
            const response = await http.getClient().request({
                method: 'get',
                url,
                params: { ...params, ...(search === '' ? {} : { search }) },
                headers: { Accept: 'application/json' },
                signal,
            });
            return JSON.parse(response.data) as SelectOption[];
        },
        { immediate: preload },
    );
    const options = opened ? async.items : initial;

    return {
        options,
        failed: async.status === 'error',
        props: {
            items: options,
            filter: false as const,
            status: async.status,
            onOpenChange: (open: boolean) => {
                if (!open || opened) return;
                setOpened(true);
                async.reload();
            },
            onQueryChange: (search: string, details: { reason: string; composing?: boolean }) => {
                if (details.reason === 'input-change' || details.reason === 'clear-press') {
                    async.setQuery(search, details);
                }
            },
        },
    };
}

function Trigger({ choice, className, children }: { choice: Choice; className?: string; children: ReactNode }) {
    return (
        <SelectTrigger
            id={choice.id}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            className={className ? `w-full ${className}` : 'w-full'}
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

/** The chosen options of a multiple combobox as chips, each with its button that removes it, before its input. */
function Chips({
    choice,
    anchor,
    label,
    placeholder,
}: {
    choice: Choice;
    anchor: RefObject<HTMLDivElement | null>;
    label: (key: string) => string;
    placeholder?: string;
}) {
    const t = useTranslator();
    return (
        <ComboboxChips ref={anchor}>
            <ComboboxValue>
                {(chosen: string[]) =>
                    chosen.map((key) => (
                        <ComboboxChip
                            key={key}
                            value={key}
                            removeLabel={t('forms.fields.select.remove', { label: label(key) })}
                        >
                            {label(key)}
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
                placeholder={placeholder}
                className="bg-transparent placeholder:text-muted-foreground"
            />
        </ComboboxChips>
    );
}

/** The items of a plain select's options, under their headings when they have some. */
function SelectOptions({ choice, isDisabled }: { choice: Choice; isDisabled: (key: string) => boolean }) {
    const item = (option: SelectOption) => (
        <SelectItem key={option.value} value={option.value} disabled={isDisabled(option.value)}>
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

/**
 * A combobox's list of `options`, under their headings when the choice has some, which the combobox filters as the
 * user types, or which a relationship's search has filtered. While none shows, it says why: the search is running, it
 * `failed`, or nothing matches.
 */
function Options({
    choice,
    options,
    isDisabled,
    anchor,
    failed,
}: {
    choice: Choice;
    options: SelectOption[];
    isDisabled: (key: string) => boolean;
    anchor?: RefObject<HTMLDivElement | null>;
    failed?: boolean;
}) {
    const t = useTranslator();
    const item = (option: SelectOption) => (
        <ComboboxItem key={option.value} value={option.value} label={option.label} disabled={isDisabled(option.value)}>
            {option.label}
        </ComboboxItem>
    );
    return (
        <ComboboxContent anchor={anchor}>
            <ComboboxEmpty>
                {(state) =>
                    state.loading
                        ? t('forms.fields.select.searching')
                        : failed
                          ? t('forms.fields.select.failed')
                          : t('forms.fields.select.empty')
                }
            </ComboboxEmpty>
            <ComboboxList>
                {choice.groups === null
                    ? options.map(item)
                    : choice.groups.map((group) =>
                          group.label === '' ? (
                              group.items.map(item)
                          ) : (
                              <ComboboxGroup key={group.label}>
                                  <ComboboxLabel>{group.label}</ComboboxLabel>
                                  {group.items.map(item)}
                              </ComboboxGroup>
                          ),
                      )}
            </ComboboxList>
        </ComboboxContent>
    );
}
