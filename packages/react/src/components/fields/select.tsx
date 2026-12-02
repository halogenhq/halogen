import { http } from '@inertiajs/react';
import { useEffect, useState, type ReactNode, type RefObject } from 'react';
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
import { FieldHeading } from '@/components/fields/field-label';
import { Field, FieldDescription, FieldError } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { FieldProps, Select, SelectOption } from '@/types';

/**
 * The props of a select beside the field contract: where a relationship select searches its options, and the
 * label of the record it starts with, which the edit page preloads.
 */
type Props = FieldProps<Select> & { optionsUrl: string; optionLabel?: string };

/** What every kind of select renders with. */
type Choice = {
    name: string;
    id: string;
    options: SelectOption[];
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
 * that clearing it writes `[]`.
 */
export function SelectField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled, optionsUrl, optionLabel } = props;
    const { name, required, placeholder, helperText, searchable, multiple, relationship } = component;
    const choice: Choice = {
        name,
        id,
        options: component.options ?? [],
        required,
        clearable: !!component.nullable && !required,
        disabled,
        placeholder: placeholder ?? undefined,
        invalid: !!error,
        describedBy: ariaDescribedBy,
        onBlur,
    };
    const single = { choice, value: toKey(value), onChange: (key: string | null) => onChange(key) };
    const list = { choice, value: toList(value), onChange: (keys: string[]) => onChange(keys) };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {relationship ? (
                <RelationshipSingle
                    {...single}
                    label={optionLabel}
                    url={`${optionsUrl}/fields/${encodeURIComponent(name)}/options`}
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
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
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

type SingleProps = { choice: Choice; value: string | null; onChange: (key: string | null) => void };

type ListProps = { choice: Choice; value: string[]; onChange: (keys: string[]) => void };

function PlainSingle({ choice, value, onChange }: SingleProps) {
    const items: { value: string | null; label: string }[] = choice.options;
    // Without a value-less item, a chosen option couldn't be cleared from the select itself.
    const all = choice.clearable ? [{ value: null, label: choice.placeholder ?? '—' }, ...items] : items;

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
                {all.map((item) => (
                    <SelectItem key={item.value ?? ''} value={item.value}>
                        {item.value === null ? <span className="text-muted-foreground">{item.label}</span> : item.label}
                    </SelectItem>
                ))}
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
                {choice.options.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                        {option.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </SelectRoot>
    );
}

function SearchableSingle({ choice, value, onChange }: SingleProps) {
    return (
        <Combobox
            {...optionProps}
            items={choice.options}
            name={choice.name}
            required={choice.required}
            disabled={choice.disabled}
            value={find(choice.options, value)}
            onValueChange={(option) => onChange(option?.value ?? null)}
        >
            <SearchInput choice={choice} />
            <Options />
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
            items={choice.options}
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
            <Options anchor={anchor} />
        </Combobox>
    );
}

/**
 * A combobox over a related model's records, searched on the server as the user types. It starts with
 * the chosen record, labelled by the preloaded label, and loads the first records when it opens.
 */
function RelationshipSingle({ choice, value, onChange, label, url }: SingleProps & { label?: string; url: string }) {
    const [initial] = useState(() => (value === null ? null : { value, label: label ?? value }));
    // The chosen record keeps its label while the options show the results of another search.
    const [chosen, setChosen] = useState(initial);
    const [options, setOptions] = useState<SelectOption[]>(initial ? [initial] : []);
    const [loading, setLoading] = useState(false);
    const [failed, setFailed] = useState(false);
    const [search, setSearch] = useState<string | null>(null);
    const t = useTranslator();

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
            onOpenChange={(open) => {
                if (open && search === null) setSearch('');
            }}
            onInputValueChange={(text, details) => {
                if (details.reason === 'input-change' || details.reason === 'input-clear') setSearch(text);
            }}
        >
            <SearchInput choice={choice} placeholder={choice.placeholder ?? t('forms.fields.select.search')} />
            <Options
                empty={
                    loading ? t('forms.fields.select.searching') : failed ? t('forms.fields.select.failed') : undefined
                }
            />
        </Combobox>
    );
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

function Options({ anchor, empty }: { anchor?: RefObject<HTMLDivElement | null>; empty?: string }) {
    const t = useTranslator();
    return (
        <ComboboxContent anchor={anchor}>
            <ComboboxEmpty>{empty ?? t('forms.fields.select.empty')}</ComboboxEmpty>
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
