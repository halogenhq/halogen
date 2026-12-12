import { type Select, type SelectOption } from '@halogenhq/core';
import { ComboboxClear, ComboboxStatus } from '@ui-sdk/react/combobox';
import { type ListData } from '@ui-sdk/react/select';
import { ArrowDownIcon, ArrowUpIcon, XIcon } from 'lucide-react';
import { type ReactNode, type RefObject } from 'react';
import type { Choice, ListProps } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { ChipRemove } from '@/components/patterns/chip-remove';
import { Button } from '@/components/ui/button';
import {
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
    ComboboxTrigger,
    ComboboxValue,
} from '@/components/ui/combobox';
import { InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { SelectGroup, SelectItem, SelectLabel, SelectTrigger } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

/** The label of the option `key` among `options`, or the key itself when none has it. */
export function labelOf(options: SelectOption[], key: string) {
    return options.find((option) => option.value === key)?.label ?? key;
}

/**
 * The choice's options as UI SDK's list data, under their headings when they have some, each that can't be chosen
 * disabled, so that the list knows every label before it first opens.
 */
export function listData(choice: Choice, isDisabled: (key: string) => boolean): ListData {
    const item = ({ value, label }: SelectOption) => ({ value, label, disabled: isDisabled(value) });
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.flatMap((group): ListData =>
        group.label === ''
            ? group.items.map(item)
            : [{ type: 'group' as const, label: group.label, items: group.items.map(item) }],
    );
}

export function Trigger({ choice, className, children }: { choice: Choice; className?: string; children: ReactNode }) {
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

export function SearchInput({
    choice,
    placeholder = choice.placeholder ?? choice.messages.searchPrompt,
}: {
    choice: Choice;
    placeholder?: string;
}) {
    const t = useTranslator();
    return (
        <ComboboxInput
            id={choice.id}
            disabled={choice.disabled}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            placeholder={placeholder}
            showTrigger={false}
            className="w-full"
        >
            {/* The registry's clear and trigger buttons have no names, so the input's own are named in the panel's
                language. */}
            <InputGroupAddon align="inline-end">
                {choice.clearable && (
                    <ComboboxClear
                        disabled={choice.disabled}
                        aria-label={t('actions.clear')}
                        render={<InputGroupButton size="icon-xs" variant="ghost" />}
                    >
                        <XIcon className="pointer-events-none" />
                    </ComboboxClear>
                )}
                <ComboboxTrigger
                    render={<InputGroupButton size="icon-xs" variant="ghost" />}
                    disabled={choice.disabled}
                    aria-label={t('forms.fields.select.show_options')}
                    className="group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent"
                />
            </InputGroupAddon>
        </ComboboxInput>
    );
}

/** The chosen options of a multiple combobox as chips, each with its button that removes it, before its input. */
export function Chips({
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
                        <ComboboxChip key={key} value={key} showRemove={false}>
                            {label(key)}
                            <ChipRemove label={t('forms.fields.select.remove', { label: label(key) })} />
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
export function SelectOptions({ choice, isDisabled }: { choice: Choice; isDisabled: (key: string) => boolean }) {
    const item = (option: SelectOption) => (
        <SelectItem key={option.value} value={option.value} disabled={isDisabled(option.value)}>
            <OptionContent option={option} wrap={choice.wrap} />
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
 * `failed`, or nothing matches. When the server holds more records than it sent, a status under the list says how
 * many of them show, as the next page loads on scrolling to the last one.
 */
export function Options({
    choice,
    options,
    isDisabled,
    anchor,
    failed,
    searched,
    total,
}: {
    choice: Choice;
    options: SelectOption[];
    isDisabled: (key: string) => boolean;
    anchor?: RefObject<HTMLDivElement | null>;
    failed?: boolean;
    /** Whether the server's options are those of a typed search; without it, a list that hides every option was searched. */
    searched?: boolean;
    /** How many records the server's search finds, when it sends them a page at a time. */
    total?: number;
}) {
    const t = useTranslator();
    const { messages } = choice;
    const isSearch = searched ?? options.length > 0;
    const item = (option: SelectOption) => (
        <ComboboxItem key={option.value} value={option.value} label={option.label} disabled={isDisabled(option.value)}>
            <OptionContent option={option} wrap={choice.wrap} />
        </ComboboxItem>
    );
    return (
        <ComboboxContent anchor={anchor} side={choice.side}>
            <ComboboxEmpty>
                {(state) =>
                    state.loading
                        ? isSearch
                            ? messages.searching
                            : messages.loading
                        : failed
                          ? messages.failed
                          : isSearch
                            ? messages.noSearchResults
                            : messages.noOptions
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
            {total !== undefined && total > options.length && (
                <ComboboxStatus className="border-t border-border px-2 py-1.5 text-xs text-muted-foreground">
                    {(state) =>
                        state.loading ? null : t('forms.fields.select.showing', { count: state.count, total })
                    }
                </ComboboxStatus>
            )}
        </ComboboxContent>
    );
}

/** An option's label, after its image or icon, over its description, as the list shows it. */
function OptionContent({ option, wrap }: { option: SelectOption; wrap: boolean }) {
    if (!option.image && !option.icon && !option.description) {
        return wrap ? option.label : <span className="truncate">{option.label}</span>;
    }
    return (
        <span className="flex min-w-0 items-center gap-2">
            {option.image && <img src={option.image} alt="" className="size-6 shrink-0 rounded-full object-cover" />}
            {option.icon && <Icon name={option.icon} aria-hidden="true" className="size-4 shrink-0" />}
            <span className="flex min-w-0 flex-col">
                <span className={wrap ? undefined : 'truncate'}>{option.label}</span>
                {option.description && <span className="text-xs text-muted-foreground">{option.description}</span>}
            </span>
        </span>
    );
}

/** The select between its prefix and its suffix, text or icons, which aren't part of its value. */
export function Affixes({ component, children }: { component: Select; children: ReactNode }) {
    const { prefix, suffix, prefixIcon, suffixIcon } = component;
    if (!prefix && !suffix && !prefixIcon && !suffixIcon) return children;
    return (
        <div className="flex items-center gap-2">
            {(prefix || prefixIcon) && (
                <span className="flex shrink-0 items-center gap-1.5 text-sm text-muted-foreground">
                    {prefix}
                    {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" className="size-4" />}
                </span>
            )}
            <div className="min-w-0 flex-1">{children}</div>
            {(suffix || suffixIcon) && (
                <span className="flex shrink-0 items-center gap-1.5 text-sm text-muted-foreground">
                    {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" className="size-4" />}
                    {suffix}
                </span>
            )}
        </div>
    );
}

/**
 * The chosen options of a reorderable multiple select, in the order that the field writes, each with the buttons that
 * move it up and down.
 */
export function Reorder({ choice, value, onChange }: ListProps) {
    const t = useTranslator();
    if (value.length < 2) return null;
    const move = (from: number, to: number) => {
        const next = [...value];
        next.splice(to, 0, ...next.splice(from, 1));
        onChange(next);
    };
    return (
        <ol className="flex flex-col gap-1">
            {value.map((key, index) => {
                const label = labelOf(choice.options, key);
                return (
                    <li key={key} className="flex items-center gap-1 rounded-md border border-border ps-3 pe-1 text-sm">
                        <span className="min-w-0 flex-1 truncate">{label}</span>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.select.move_up', { label })}
                            disabled={choice.disabled || index === 0}
                            onClick={() => move(index, index - 1)}
                        >
                            <ArrowUpIcon />
                        </Button>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.select.move_down', { label })}
                            disabled={choice.disabled || index === value.length - 1}
                            onClick={() => move(index, index + 1)}
                        >
                            <ArrowDownIcon />
                        </Button>
                    </li>
                );
            })}
        </ol>
    );
}
