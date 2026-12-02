import type { FormDataConvertible } from '@inertiajs/core';
import { Combobox } from '@base-ui/react/combobox';
import { cn } from 'cn';
import { CheckIcon, ChevronDownIcon, XIcon } from 'lucide-react';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Select as SelectRoot, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { FieldProps, Select } from '@/types';

/** The props the Rust builder adds beside the typed `Select`: a searchable select filters its options as the user types, and a multiple one writes a list. */
type SelectProps = Select & { searchable?: boolean; multiple?: boolean };

type Choice = {
    name: string;
    id: string;
    labels: Record<string, string>;
    required: boolean;
    placeholder?: string;
    invalid: boolean;
};

export function SelectField({ component, value, error }: FieldProps<Select>) {
    const { name, label, required, placeholder, helperText, searchable, multiple } = component as SelectProps;
    const choice: Choice = {
        // A list submits one `name[]` entry per chosen value, which Inertia gathers into an array.
        name: multiple ? `${name}[]` : name,
        id: name,
        labels: component.options ?? {},
        required,
        placeholder: placeholder ?? undefined,
        invalid: !!error,
    };

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={name}>{label}</FieldLabel>
            {multiple ? (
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
    if ((component as SelectProps).multiple) {
        if (Array.isArray(value)) return value;
        return value === '' || value === undefined || value === null ? [] : [value];
    }
    return value === '' || value === undefined ? null : value;
}

function toKey(value: unknown) {
    return value === null || value === undefined ? null : String(value);
}

function toList(value: unknown) {
    return Array.isArray(value) ? value.map(String) : [];
}

function PlainSingle({ choice, value }: { choice: Choice; value: string | null }) {
    const items = Object.entries(choice.labels).map(([value, label]) => ({ value, label }));
    // Without a value-less item, a chosen option couldn't be cleared from the select itself.
    const all = choice.required ? items : [{ value: null, label: choice.placeholder ?? '—' }, ...items];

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
        <SelectRoot multiple name={choice.name} required={choice.required} defaultValue={value}>
            <SelectTrigger id={choice.id} aria-invalid={choice.invalid} className="w-full">
                <SelectValue>
                    {(chosen: string[]) =>
                        chosen.length > 0 ? (
                            chosen.map((key) => choice.labels[key] ?? key).join(', ')
                        ) : (
                            <span className="text-muted-foreground">{choice.placeholder}</span>
                        )
                    }
                </SelectValue>
            </SelectTrigger>
            <SelectContent>
                {Object.entries(choice.labels).map(([key, label]) => (
                    <SelectItem key={key} value={key}>
                        {label}
                    </SelectItem>
                ))}
            </SelectContent>
        </SelectRoot>
    );
}

const control =
    'flex min-h-8 w-full items-center gap-1 rounded-lg border border-input bg-transparent text-sm transition-colors focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 has-aria-invalid:border-destructive has-aria-invalid:ring-3 has-aria-invalid:ring-destructive/20 dark:bg-input/30 dark:has-aria-invalid:border-destructive/50 dark:has-aria-invalid:ring-destructive/40';
const input = 'h-7 min-w-12 flex-1 bg-transparent outline-none placeholder:text-muted-foreground';
const iconButton =
    'flex size-6 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:text-foreground [&_svg]:size-4';

function SearchableSingle({ choice, value }: { choice: Choice; value: string | null }) {
    const keys = Object.keys(choice.labels);

    return (
        <Combobox.Root
            items={keys}
            itemToStringLabel={(key: string) => choice.labels[key] ?? key}
            name={choice.name}
            required={choice.required}
            defaultValue={value}
        >
            <Combobox.InputGroup className={cn(control, 'pr-1 pl-2.5')}>
                <Combobox.Input
                    id={choice.id}
                    aria-invalid={choice.invalid}
                    placeholder={choice.placeholder}
                    className={input}
                />
                {!choice.required && (
                    <Combobox.Clear aria-label="Clear" className={iconButton}>
                        <XIcon />
                    </Combobox.Clear>
                )}
                <Combobox.Trigger aria-label="Show options" className={iconButton}>
                    <ChevronDownIcon />
                </Combobox.Trigger>
            </Combobox.InputGroup>
            <Options labels={choice.labels} />
        </Combobox.Root>
    );
}

function SearchableMultiple({ choice, value }: { choice: Choice; value: string[] }) {
    const keys = Object.keys(choice.labels);

    return (
        <Combobox.Root
            multiple
            items={keys}
            itemToStringLabel={(key: string) => choice.labels[key] ?? key}
            name={choice.name}
            required={choice.required}
            defaultValue={value}
        >
            <Combobox.InputGroup className={cn(control, 'px-1 py-0.5')}>
                <Combobox.Chips className="flex flex-1 flex-wrap items-center gap-1">
                    <Combobox.Value>
                        {(chosen: string[]) =>
                            chosen.map((key) => (
                                <Combobox.Chip
                                    key={key}
                                    className="flex h-6 items-center gap-1 rounded-md bg-secondary pr-0.5 pl-2 text-xs font-medium text-secondary-foreground outline-none data-highlighted:ring-2 data-highlighted:ring-ring/50"
                                >
                                    {choice.labels[key] ?? key}
                                    <Combobox.ChipRemove
                                        aria-label={`Remove ${choice.labels[key] ?? key}`}
                                        className="flex size-5 items-center justify-center rounded-sm text-muted-foreground hover:text-foreground [&_svg]:size-3"
                                    >
                                        <XIcon />
                                    </Combobox.ChipRemove>
                                </Combobox.Chip>
                            ))
                        }
                    </Combobox.Value>
                    <Combobox.Input
                        id={choice.id}
                        aria-invalid={choice.invalid}
                        placeholder={choice.placeholder}
                        className={cn(input, 'px-1.5')}
                    />
                </Combobox.Chips>
                <Combobox.Trigger aria-label="Show options" className={iconButton}>
                    <ChevronDownIcon />
                </Combobox.Trigger>
            </Combobox.InputGroup>
            <Options labels={choice.labels} />
        </Combobox.Root>
    );
}

function Options({ labels }: { labels: Record<string, string> }) {
    return (
        <Combobox.Portal>
            <Combobox.Positioner sideOffset={4} className="isolate z-50">
                <Combobox.Popup className="max-h-(--available-height) w-(--anchor-width) min-w-36 origin-(--transform-origin) overflow-hidden rounded-lg bg-popover text-popover-foreground shadow-md ring-1 ring-foreground/10 duration-100 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95">
                    <Combobox.Empty className="px-2 py-1.5 text-sm text-muted-foreground empty:hidden">
                        No options found.
                    </Combobox.Empty>
                    <Combobox.List className="max-h-72 scroll-py-1 overflow-y-auto p-1 data-empty:p-0">
                        {(key: string) => (
                            <Combobox.Item
                                key={key}
                                value={key}
                                className="relative flex w-full cursor-default items-center gap-1.5 rounded-md py-1 pr-8 pl-1.5 text-sm outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                            >
                                {labels[key] ?? key}
                                <Combobox.ItemIndicator className="pointer-events-none absolute right-2 flex size-4 items-center justify-center [&_svg]:size-4">
                                    <CheckIcon />
                                </Combobox.ItemIndicator>
                            </Combobox.Item>
                        )}
                    </Combobox.List>
                </Combobox.Popup>
            </Combobox.Positioner>
        </Combobox.Portal>
    );
}
