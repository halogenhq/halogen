import { type Select, type SelectOption } from '@halogenhq/core';
import { ComboboxClear, ComboboxInput } from '@ui-sdk/react/combobox';
import { type ListData } from '@ui-sdk/react/select';
import { ArrowDownIcon, ArrowUpIcon, XIcon } from 'lucide-react';
import { Fragment, useRef, type ComponentProps, type ReactNode, type RefObject } from 'react';
import { chipsBox, controlState, groupControlState } from '@/components/fields/control-state';
import type { Choice, ListProps } from '@/components/fields/select';
import { Icon } from '@/components/icon';
import { ChipRemove } from '@/components/patterns/chip-remove';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import { Button } from '@/components/ui/button';
import {
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxGroup,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxSeparator,
    ComboboxTrigger,
    ComboboxValue,
} from '@/components/ui/combobox';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The key itself when no option has it.
export function labelOf(options: SelectOption[], key: string) {
    return options.find((option) => option.value === key)?.label ?? key;
}

// UI SDK's list knows every label from it before it first opens.
export function listData(choice: Choice, isDisabled: (key: string) => boolean): ListData {
    const item = ({ value, label }: SelectOption) => ({
        value,
        label,
        disabled: isDisabled(value),
        // A user may know a country by its code.
        keywords: choice.codes ? [value] : undefined,
    });
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.flatMap((group): ListData =>
        group.label === ''
            ? group.items.map(item)
            : [{ type: 'group' as const, label: group.label, items: group.items.map(item) }],
    );
}

// A read-only or disabled select reads as text: its state's edge and no chevron, which offers nothing to open.
export function Trigger({ choice, className, children }: { choice: Choice; className?: string; children: ReactNode }) {
    return (
        <SelectTrigger
            id={choice.id}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            className={cn(
                // The input's text size on a phone, where a smaller one would zoom the page on focus.
                'w-full data-[size=default]:h-control max-md:text-base dark:hover:bg-transparent',
                controlState(choice),
                isLocked(choice) && '[&>svg:last-child]:hidden',
                className,
            )}
        >
            {children}
        </SelectTrigger>
    );
}

// A plain select and a tree have button triggers, so the clear must be a sibling of the trigger.
export function ClearButton({ className, ...props }: ComponentProps<typeof Button>) {
    const t = useTranslator();
    return (
        <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-label={t('actions.clear')}
            className={cn('absolute end-9 top-1/2 -translate-y-1/2 text-muted-foreground', className)}
            {...props}
        >
            <XIcon aria-hidden="true" className="size-4" />
        </Button>
    );
}

// Whether the user can't change the choice, which then shows no clear, chevron or option form.
export function isLocked(choice: Pick<Choice, 'disabled' | 'readOnly'>) {
    return choice.disabled || choice.readOnly;
}

// Selects the chosen label as the list opens and once it closes, so that what the user types replaces it.
export function useSelectedLabel() {
    const input = useRef<HTMLInputElement>(null);
    return {
        input,
        onOpenChange: (open: boolean, { reason }: { reason: string }) => {
            if (open && reason !== 'input-change') input.current?.select();
        },
        onOpenChangeComplete: (open: boolean) => {
            if (!open && document.activeElement === input.current) input.current?.select();
        },
    };
}

// The input of a single combobox, after it its clear button and then its chevron, with `actions` before them. The
// registry's input fades a disabled control, so the group is composed here to draw the field's own states.
export function SearchInput({
    ref,
    anchor,
    choice,
    placeholder = choice.placeholder,
    actions,
}: {
    ref: RefObject<HTMLInputElement | null>;
    // The box, which the list opens beside, as wide as it.
    anchor: RefObject<HTMLDivElement | null>;
    choice: Choice;
    placeholder?: string;
    actions?: ReactNode;
}) {
    const t = useTranslator();
    return (
        <InputGroup ref={anchor} className={cn('h-control', controlState(choice))}>
            <ComboboxInput
                ref={ref}
                id={choice.id}
                disabled={choice.disabled}
                onBlur={choice.onBlur}
                aria-invalid={choice.invalid}
                aria-describedby={choice.describedBy}
                placeholder={isLocked(choice) && !choice.waiting ? undefined : placeholder}
                render={<InputGroupInput className={groupControlState(choice)} />}
            />
            {!isLocked(choice) && (
                <InputGroupAddon align="inline-end">
                    {actions}
                    {choice.clearable && (
                        <ComboboxClear
                            aria-label={t('actions.clear')}
                            render={<InputGroupButton size="icon-xs" variant="ghost" />}
                        >
                            <XIcon className="pointer-events-none size-4" />
                        </ComboboxClear>
                    )}
                    <ComboboxTrigger
                        render={<InputGroupButton size="icon-xs" variant="ghost" />}
                        aria-label={t('forms.fields.select.show_options')}
                        className="data-pressed:bg-transparent"
                    />
                </InputGroupAddon>
            )}
        </InputGroup>
    );
}

export function Chips({
    choice,
    anchor,
    label,
    placeholder,
    actions,
}: {
    choice: Choice;
    anchor: RefObject<HTMLDivElement | null>;
    label: (key: string) => string;
    placeholder?: string;
    actions?: ReactNode;
}) {
    const t = useTranslator();
    const locked = isLocked(choice);
    return (
        <ComboboxChips ref={anchor} className={cn(chipsBox, controlState(choice))}>
            <ComboboxValue>
                {(chosen: string[]) =>
                    chosen.map((key) => (
                        <ComboboxChip
                            key={key}
                            value={key}
                            showRemove={false}
                            className="bg-secondary"
                            suppressHydrationWarning={choice.codes}
                        >
                            {label(key)}
                            {!locked && <ChipRemove label={t('forms.fields.select.remove', { label: label(key) })} />}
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
                placeholder={locked && !choice.waiting ? undefined : placeholder}
                className="bg-transparent placeholder:text-muted-foreground max-md:text-base"
            />
            {!locked && actions}
        </ComboboxChips>
    );
}

export function SelectOptions({ choice, isDisabled }: { choice: Choice; isDisabled: (key: string) => boolean }) {
    const item = (option: SelectOption) => (
        <SelectItem key={option.value} value={option.value} disabled={isDisabled(option.value)}>
            <OptionContent option={option} />
        </SelectItem>
    );
    if (choice.options.length === 0) {
        return (
            <SelectItem value="" disabled>
                {choice.messages.empty}
            </SelectItem>
        );
    }
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.map((group, index) =>
        group.label === '' ? (
            <Fragment key={index}>
                {index > 0 && <SelectSeparator />}
                {group.items.map(item)}
            </Fragment>
        ) : (
            <SelectGroup key={group.label} className="p-0 not-first:mt-1.5">
                <SelectLabel>{group.label}</SelectLabel>
                {group.items.map(item)}
            </SelectGroup>
        ),
    );
}

// A combobox's list, which the combobox filters as the user types or a relationship's search has filtered, says why it
// shows no option, and under it how many of the server's records show, as the next page loads on scrolling. `create`
// ends the list, as the option that creates a record from what the user typed.
export function Options({
    choice,
    options,
    isDisabled,
    anchor,
    failed,
    total,
    create,
}: {
    choice: Choice;
    options: SelectOption[];
    isDisabled: (key: string) => boolean;
    anchor: RefObject<HTMLDivElement | null>;
    failed?: boolean;
    // How many records the server's search finds, when it sends them a page at a time.
    total?: number;
    create?: ReactNode;
}) {
    const t = useTranslator();
    const { messages } = choice;
    const item = (option: SelectOption) => (
        <ComboboxItem key={option.value} value={option.value} label={option.label} disabled={isDisabled(option.value)}>
            <OptionContent option={option} />
        </ComboboxItem>
    );
    return (
        <ComboboxContent anchor={anchor} side={choice.side}>
            <ComboboxEmpty>
                {(state) => (state.loading ? messages.loading : failed ? messages.failed : messages.empty)}
            </ComboboxEmpty>
            <ComboboxList>
                {choice.groups === null
                    ? options.map(item)
                    : choice.groups.map((group, index) =>
                          group.label === '' ? (
                              <Fragment key={index}>
                                  {index > 0 && <ComboboxSeparator />}
                                  {group.items.map(item)}
                              </Fragment>
                          ) : (
                              <ComboboxGroup key={group.label}>
                                  <ComboboxLabel>{group.label}</ComboboxLabel>
                                  {group.items.map(item)}
                              </ComboboxGroup>
                          ),
                      )}
                {create}
            </ComboboxList>
            {failed && options.length > 0 && <ComboboxNote>{messages.failed}</ComboboxNote>}
            {!failed && total !== undefined && total > options.length && (
                <ComboboxNote>
                    {(state) =>
                        state.loading ? null : t('forms.fields.select.showing', { count: state.count, total })
                    }
                </ComboboxNote>
            )}
        </ComboboxContent>
    );
}

function OptionContent({ option }: { option: SelectOption }) {
    if (!option.image && !option.icon && !option.description) return option.label;
    return (
        <span className="flex min-w-0 items-center gap-2">
            {option.image && <img src={option.image} alt="" className="size-6 shrink-0 rounded-full object-cover" />}
            {option.icon && <Icon name={option.icon} aria-hidden="true" className="size-4 shrink-0" />}
            <span className="flex min-w-0 flex-col">
                <span>{option.label}</span>
                {option.description && <span className="text-xs text-muted-foreground">{option.description}</span>}
            </span>
        </span>
    );
}

// The prefix and the suffix aren't part of the select's value.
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

// In the order that the field writes.
export function Reorder({ choice, value, onChange }: ListProps) {
    const t = useTranslator();
    if (isLocked(choice) || value.length < 2) return null;
    const move = (from: number, to: number) => {
        const next = [...value];
        next.splice(to, 0, ...next.splice(from, 1));
        onChange(next);
    };
    return (
        <ol className="flex flex-col gap-1">
            {value.map((key, index) => {
                const label = choice.label(key);
                return (
                    <li key={key} className="flex items-center gap-1 rounded-md border border-border ps-3 pe-1 text-sm">
                        <span className="min-w-0 flex-1 truncate">{label}</span>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.select.move_up', { label })}
                            disabled={index === 0}
                            onClick={() => move(index, index - 1)}
                        >
                            <ArrowUpIcon />
                        </Button>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('forms.fields.select.move_down', { label })}
                            disabled={index === value.length - 1}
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
