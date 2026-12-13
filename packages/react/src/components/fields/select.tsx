import {
    afterWrites,
    errorId,
    type FieldProps,
    type OptionLabels,
    type Select,
    type SelectOption,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { SelectClear } from '@ui-sdk/react/select';
import { XIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import {
    Affixes,
    Chips,
    isLocked,
    labelOf,
    listData,
    Options,
    Reorder,
    SearchInput,
    SelectOptions,
    Trigger,
} from '@/components/fields/select-parts';
import { type Related, RelationshipMultiple, RelationshipSingle } from '@/components/fields/select-relationship';
import { Button } from '@/components/ui/button';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectValue } from '@/components/ui/select';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { useTranslator } from '@/lib/i18n';

/**
 * The props of a select beside the field contract: the resource's URL, under which a relationship select searches its
 * options and a dependent select loads them, the label of the record that a relationship select starts with, or the
 * options of the records that a `belongs_to_many` select starts with, which the edit page preloads, the value of the
 * field that a dependent select's options depend on, or a list of the values of the fields its `optionsFrom` names,
 * and the route key of the record being edited, which a relationship select that ignores it sends with its searches.
 */
type Props = FieldProps<Select> & {
    /**
     * The field's path in the form's schema, which its option searches name it by: its name, or in a list's items, a
     * path such as `sections.story.post_id`, which every item shares.
     */
    path?: string;
    optionsUrl: string;
    optionLabel?: OptionLabels[string];
    parentValue?: FormDataConvertible;
    recordKey?: string;
};

/** Options shown under a heading, or without one when `label` is empty. */
export type Group = { label: string; items: SelectOption[] };

/** The texts that a select's list shows in place of options: the field's own, or else the catalog's. */
type Messages = {
    loading: string;
    searching: string;
    failed: string;
    noOptions: string;
    noSearchResults: string;
    searchPrompt?: string;
};

/** What every kind of select renders with. */
export type Choice = {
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
    readOnly: boolean;
    placeholder?: string;
    invalid: boolean;
    describedBy?: string;
    onBlur?: () => void;
    messages: Messages;
    /** Whether an option's label wraps, rather than being cut short. */
    wrap: boolean;
    /** The side that the list opens on, when the field sets one. */
    side?: 'top' | 'bottom';
};

/**
 * A select whose value is the chosen option's, or `null` for no choice. A multiple select's value is a list, so
 * that clearing it writes `[]`. A select whose options depend on other fields loads them for those fields' values.
 */
export function SelectField(props: Props) {
    const { component, value, onBlur, id, ariaDescribedBy, error, disabled, optionLabel, parentValue } = props;
    const { name, required, placeholder, searchable, multiple, relationship, optionsFrom, boolean } = component;
    // A relationship select's records, and a search-results select's options, come from the server as the user types.
    const remote = !!relationship || !!component.searchResults;
    const field = encodeURIComponent(props.path ?? name);
    const url = `${props.optionsUrl}/fields/${field}/options`;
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
        clearable: !!component.nullable && !required && !component.withoutSelectablePlaceholder,
        disabled: disabled || !!dependent?.loading,
        readOnly: !!component.readOnly,
        placeholder: placeholder ?? undefined,
        invalid: !!error,
        describedBy: ariaDescribedBy,
        onBlur,
        messages: {
            loading: component.loadingMessage ?? t('forms.fields.select.searching'),
            searching: component.searchingMessage ?? t('forms.fields.select.searching'),
            failed: t('forms.fields.select.failed'),
            noOptions: component.noOptionsMessage ?? t('forms.fields.select.empty'),
            noSearchResults: component.noSearchResultsMessage ?? t('forms.fields.select.empty'),
            searchPrompt: component.searchPrompt ?? undefined,
        },
        wrap: !component.withoutOptionLabelWrapping,
        side: component.position ?? undefined,
    };
    // Until its options first load, a dependent select shows no choice rather than the bare value.
    const shown = dependent && !dependent.loaded ? null : value;
    const single = { choice, value: toKey(shown), onChange: (key: string | null) => onChange(key) };
    const list = { choice, value: toList(shown), onChange: (keys: string[]) => onChange(keys) };
    const related: Related = {
        url,
        preload: !!relationship?.preload,
        params: relationship?.ignoreRecord && props.recordKey !== undefined ? { record: props.recordKey } : {},
        debounce: component.searchDebounce ?? undefined,
        optionForm: {
            url: `${props.optionsUrl}/fields/${field}/option-form`,
            create: !!component.createOptionForm && !disabled && !component.readOnly,
            edit: !!component.editOptionForm && !disabled && !component.readOnly,
            label: component.label,
            titleAttribute: relationship?.titleAttribute,
        },
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <Affixes component={component}>
                {remote && multiple ? (
                    <RelationshipMultiple
                        {...list}
                        labels={Array.isArray(optionLabel) ? optionLabel : []}
                        related={related}
                    />
                ) : remote ? (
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
            </Affixes>
            {component.reorderable && multiple && !relationship && (
                <Reorder choice={choice} value={list.value} onChange={list.onChange} />
            )}
            <FieldHelperText component={component} id={id} value={value} />
            {dependent?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

/** How long a dependent select waits for its parents' values to settle before it loads the options. */
export const DEBOUNCE_MS = 250;

type DependentOptions = { options: SelectOption[]; loading: boolean; loaded: boolean; failed: boolean };

/**
 * The options of a dependent select, from the field-options endpoint at `url` for the value of its parent, which it
 * sends as `?parent=3`, or for the values of its parents, which it sends as `?parent[]=3&parent[]=en`: at once for the
 * values the form starts with, and a moment after a parent changes, which drops the choices that the new options don't
 * include. While a parent has no value, `parents` is `null` and there are no options. `null` for a select whose
 * options don't depend on a field. A request waits for a save in flight (see `afterWrites`).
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
                    await afterWrites();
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
    const t = useTranslator();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const clears = choice.clearable && !isLocked(choice);

    return (
        <SelectRoot
            virtualFocus
            name={choice.name}
            items={listData(choice, isDisabled)}
            // A nullable column with no value reads as a dash, unless the field has a placeholder of its own.
            placeholder={choice.placeholder ?? (choice.clearable ? '—' : undefined)}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <div className="relative">
                <Trigger choice={choice}>
                    <SelectValue className={clears && value !== null ? 'pe-7' : undefined} />
                </Trigger>
                {clears && (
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
            <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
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
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <Trigger choice={choice}>
                <SelectValue />
            </Trigger>
            <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
                <SelectOptions choice={choice} isDisabled={isDisabled} />
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value, onChange }: SingleProps) {
    const announcement = useListAnnouncement();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    return (
        <Combobox
            announcement={announcement}
            items={listData(choice, isDisabled)}
            itemToLabel={(key) => labelOf(choice.options, key)}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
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
    const announcement = useListAnnouncement();

    return (
        <Combobox
            multiple
            announcement={announcement}
            items={listData(choice, isDisabled)}
            itemToLabel={label}
            maxSelected={choice.maxItems ?? undefined}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            readOnly={choice.readOnly}
            value={value}
            onValueChange={onChange}
        >
            <Chips choice={choice} anchor={anchor} label={label} placeholder={choice.placeholder} />
            <Options choice={choice} options={choice.options} isDisabled={isDisabled} anchor={anchor} />
        </Combobox>
    );
}
