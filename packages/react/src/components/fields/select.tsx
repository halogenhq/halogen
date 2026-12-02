import type { FormDataConvertible } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { useEffect, useState, type RefObject } from 'react';
import {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxValue,
    useComboboxAnchor,
} from '@/components/ui/combobox';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { FieldProps, Select, SelectOption } from '@/types';

/**
 * The props of a select beside its schema: where a relationship select searches its options, and the
 * label of the record it starts with, which the edit page preloads.
 */
type Props = FieldProps<Select> & { optionsUrl: string; optionLabel?: string };

type Choice = {
    name: string;
    id: string;
    options: SelectOption[];
    required: boolean;
    clearable: boolean;
    placeholder?: string;
    invalid: boolean;
};

export function SelectField({ component, value, error, optionsUrl, optionLabel }: Props) {
    const { name, label, required, placeholder, helperText, searchable, multiple, relationship } = component;
    const choice: Choice = {
        // A list submits one `name[]` entry per chosen value, which Inertia gathers into an array.
        name: multiple ? `${name}[]` : name,
        id: name,
        options: component.options ?? [],
        required,
        clearable: !!component.nullable && !required,
        placeholder: placeholder ?? undefined,
        invalid: !!error,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            {relationship ? (
                <RelationshipSingle
                    choice={choice}
                    value={toKey(value)}
                    label={optionLabel}
                    url={`${optionsUrl}/fields/${encodeURIComponent(name)}/options`}
                />
            ) : multiple ? (
                searchable ? (
                    <SearchableMultiple choice={choice} value={toList(value)} />
                ) : (
                    <PlainMultiple choice={choice} value={toList(value)} />
                )
            ) : searchable ? (
                <SearchableSingle choice={choice} value={toKey(value)} />
            ) : (
                <PlainSingle choice={choice} value={toKey(value)} />
            )}
            {helperText && <FieldDescription>{helperText}</FieldDescription>}
            <FieldError>{error}</FieldError>
        </Field>
    );
}

/** Sends `null` for no choice, and always a list from a multiple select, so that clearing it writes `[]`. */
export function transform(component: Select, value: FormDataConvertible) {
    if (component.multiple) {
        if (Array.isArray(value)) return value;
        return value === '' || value === undefined || value === null ? [] : [value];
    }
    return value === '' || value === undefined ? null : value;
}

/** The option key of a value: its string, or `null` for none. */
export function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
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

function PlainSingle({ choice, value }: { choice: Choice; value: string | null }) {
    const items: { value: string | null; label: string }[] = choice.options;
    // Without a value-less item, a chosen option couldn't be cleared from the select itself.
    const all = choice.clearable ? [{ value: null, label: choice.placeholder ?? '—' }, ...items] : items;

    return (
        <SelectRoot name={choice.name} items={all} required={choice.required} defaultValue={value}>
            <SelectTrigger id={choice.id} aria-invalid={choice.invalid} className="w-full">
                <SelectValue placeholder={choice.placeholder} />
            </SelectTrigger>
            <SelectContent>
                {all.map((item) => (
                    <SelectItem key={item.value ?? ''} value={item.value}>
                        {item.value === null ? <span className="text-muted-foreground">{item.label}</span> : item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </SelectRoot>
    );
}

function PlainMultiple({ choice, value }: { choice: Choice; value: string[] }) {
    return (
        <SelectRoot multiple name={choice.name} items={choice.options} required={choice.required} defaultValue={value}>
            <SelectTrigger id={choice.id} aria-invalid={choice.invalid} className="w-full">
                <SelectValue>
                    {(chosen: string[]) =>
                        chosen.length > 0 ? (
                            chosen.map((key) => find(choice.options, key)?.label ?? key).join(', ')
                        ) : (
                            <span className="text-muted-foreground">{choice.placeholder}</span>
                        )
                    }
                </SelectValue>
            </SelectTrigger>
            <SelectContent>
                {choice.options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                        {option.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value }: { choice: Choice; value: string | null }) {
    return (
        <Combobox
            {...optionProps}
            items={choice.options}
            name={choice.name}
            required={choice.required}
            defaultValue={find(choice.options, value)}
        >
            <ComboboxInput
                id={choice.id}
                aria-invalid={choice.invalid}
                placeholder={choice.placeholder}
                showClear={choice.clearable}
                className="w-full"
            />
            <Options />
        </Combobox>
    );
}

function SearchableMultiple({ choice, value }: { choice: Choice; value: string[] }) {
    const anchor = useComboboxAnchor();
    const chosen = value.flatMap((key) => find(choice.options, key) ?? []);

    return (
        <Combobox
            {...optionProps}
            multiple
            items={choice.options}
            name={choice.name}
            required={choice.required}
            defaultValue={chosen}
        >
            <ComboboxChips ref={anchor}>
                <ComboboxValue>
                    {(chosen: SelectOption[]) =>
                        chosen.map((option) => (
                            <ComboboxChip key={option.value} removeLabel={`Remove ${option.label}`}>
                                {option.label}
                            </ComboboxChip>
                        ))
                    }
                </ComboboxValue>
                <ComboboxChipsInput
                    id={choice.id}
                    aria-invalid={choice.invalid}
                    placeholder={choice.placeholder}
                    className="bg-transparent placeholder:text-muted-foreground"
                />
            </ComboboxChips>
            <Options anchor={anchor} />
        </Combobox>
    );
}

/**
 * A combobox over a related model's records, searched on the server as the user types. It starts with
 * the chosen record, labelled by the preloaded label, and loads the first records when it opens.
 */
function RelationshipSingle({
    choice,
    value,
    label,
    url,
}: {
    choice: Choice;
    value: string | null;
    label?: string;
    url: string;
}) {
    const initial = value === null ? null : { value, label: label ?? value };
    const [options, setOptions] = useState<SelectOption[]>(initial ? [initial] : []);
    const [loading, setLoading] = useState(false);
    const [failed, setFailed] = useState(false);
    const [search, setSearch] = useState<string | null>(null);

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
                    params: search === '' ? {} : { search },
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
    }, [search, url]);

    return (
        <Combobox
            {...optionProps}
            items={options}
            filter={null}
            name={choice.name}
            required={choice.required}
            defaultValue={initial}
            onOpenChange={(open) => {
                if (open && search === null) setSearch('');
            }}
            onInputValueChange={(text, details) => {
                if (details.reason === 'input-change' || details.reason === 'input-clear') setSearch(text);
            }}
        >
            <ComboboxInput
                id={choice.id}
                aria-invalid={choice.invalid}
                placeholder={choice.placeholder ?? 'Search…'}
                showClear={choice.clearable}
                className="w-full"
            />
            <Options empty={loading ? 'Searching…' : failed ? "The options couldn't be loaded." : undefined} />
        </Combobox>
    );
}

function Options({ anchor, empty }: { anchor?: RefObject<HTMLDivElement | null>; empty?: string }) {
    return (
        <ComboboxContent anchor={anchor}>
            <ComboboxEmpty>{empty ?? 'No options found.'}</ComboboxEmpty>
            <ComboboxList>
                {(option: SelectOption) => (
                    <ComboboxItem key={option.value} value={option}>
                        {option.label}
                    </ComboboxItem>
                )}
            </ComboboxList>
        </ComboboxContent>
    );
}
