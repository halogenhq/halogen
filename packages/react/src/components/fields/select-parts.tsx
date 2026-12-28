import type { SelectOption } from '@halogenhq/core';
import { ComboboxClear, ComboboxInput } from '@ui-sdk/react/combobox';
import { type ListData } from '@ui-sdk/react/select';
import { XIcon } from 'lucide-react';
import { Fragment, useRef, type ComponentProps, type ReactNode, type RefObject } from 'react';
import type { Choice } from '@/components/fields/select';
import { InsideLabel } from '@/components/fields/field-label';
import { CHIPS_BOX, ValueChips } from '@/components/fields/value-chips';
import { Icon } from '@/components/icon';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import {
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxGroup,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxSeparator,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { FieldLabel } from '@/components/ui/field';
import {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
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

// A select that can't change shows no chevron, which offers nothing to open.
export function Trigger({
    choice,
    clears,
    className,
    children,
}: {
    choice: Choice;
    // Whether a `ClearButton` sits before the chevron.
    clears?: boolean;
    className?: string;
    children: ReactNode;
}) {
    const { labelInside } = choice;
    const trigger = (
        <SelectTrigger
            id={choice.id}
            onBlur={choice.onBlur}
            aria-invalid={choice.invalid}
            aria-describedby={choice.describedBy}
            className={cn(
                // The input's text size on a phone, where a smaller one would zoom the page on focus.
                'w-full max-md:text-base',
                isLocked(choice) && '[&>svg:last-child]:hidden',
                className,
            )}
        >
            <span className={cn('flex min-w-0 flex-1 items-center gap-2', clears && 'pe-8')}>
                {labelInside && (
                    <span aria-hidden="true" className="min-w-0 truncate font-medium text-foreground">
                        {labelInside}
                    </span>
                )}
                <Prefix choice={choice} />
                {children}
                <Suffix choice={choice} />
            </span>
        </SelectTrigger>
    );
    if (!labelInside) return trigger;
    // A button holds no label, so the one tied to it is for screen readers.
    return (
        <>
            <FieldLabel htmlFor={choice.id} className="sr-only" data-field-control={choice.id}>
                {labelInside}
            </FieldLabel>
            {trigger}
        </>
    );
}

// A plain select and a tree have button triggers, so the clear must be a sibling of the trigger.
export function ClearButton({ className, ...props }: ComponentProps<typeof InputGroupButton>) {
    const t = useTranslator();
    return (
        <InputGroupButton
            size="icon-xs"
            aria-label={t('actions.clear')}
            className={cn('absolute end-9 top-1/2 -translate-y-1/2 text-muted-foreground', className)}
            {...props}
        >
            <XIcon aria-hidden="true" />
        </InputGroupButton>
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

// The input of a single combobox, after it its clear button and then its chevron, with `actions` before them, which the
// registry's own input has no place for.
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
        <InputGroup ref={anchor}>
            {choice.labelInside && <InsideLabel label={choice.labelInside} id={choice.id} />}
            {hasPrefix(choice) && (
                <InputGroupAddon align="inline-start">
                    <Prefix choice={choice} />
                </InputGroupAddon>
            )}
            <ComboboxInput
                ref={ref}
                id={choice.id}
                disabled={choice.disabled}
                onBlur={choice.onBlur}
                aria-invalid={choice.invalid}
                aria-describedby={choice.describedBy}
                placeholder={isLocked(choice) && !choice.waiting ? undefined : placeholder}
                render={<InputGroupInput className="text-ellipsis" />}
            />
            {(!isLocked(choice) || hasSuffix(choice)) && (
                <InputGroupAddon align="inline-end">
                    <Suffix choice={choice} />
                    {!isLocked(choice) && (
                        <>
                            {actions}
                            {choice.clearable && (
                                <ComboboxClear
                                    aria-label={t('actions.clear')}
                                    render={<InputGroupButton size="icon-xs" variant="ghost" />}
                                >
                                    <XIcon />
                                </ComboboxClear>
                            )}
                            <ComboboxTrigger
                                render={<InputGroupButton size="icon-xs" variant="ghost" />}
                                aria-label={t('forms.fields.select.show_options')}
                                className="data-pressed:bg-transparent"
                            />
                        </>
                    )}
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
    onReorder,
}: {
    choice: Choice;
    anchor: RefObject<HTMLDivElement | null>;
    label: (key: string) => string;
    placeholder?: string;
    actions?: ReactNode;
    // In a select whose choices the user orders.
    onReorder?: (keys: string[]) => void;
}) {
    const t = useTranslator();
    const locked = isLocked(choice);
    return (
        <ComboboxChips ref={anchor} className={cn(CHIPS_BOX, choice.disabled && 'opacity-50')}>
            <Prefix choice={choice} />
            <ValueChips
                nameOf={label}
                removeLabel={locked ? undefined : (name) => t('forms.fields.select.remove', { label: name })}
                onReorder={locked ? undefined : onReorder}
                buttons
                suppressHydrationWarning={choice.codes}
            />
            <ComboboxChipsInput
                id={choice.id}
                disabled={choice.disabled}
                onBlur={choice.onBlur}
                aria-invalid={choice.invalid}
                aria-describedby={choice.describedBy}
                placeholder={locked && !choice.waiting ? undefined : placeholder}
                className="placeholder:text-muted-foreground max-md:text-base"
            />
            {!locked && actions}
            <Suffix choice={choice} />
        </ComboboxChips>
    );
}

export function SelectOptions({ choice, isDisabled }: { choice: Choice; isDisabled: (key: string) => boolean }) {
    const isPictured = choice.options.some(({ image }) => image);
    const item = (option: SelectOption) => (
        <SelectItem key={option.value} value={option.value} disabled={isDisabled(option.value)}>
            <OptionContent option={option} isPictured={isPictured} />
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
    const isPictured = options.some(({ image }) => image);
    const item = (option: SelectOption) => (
        <ComboboxItem key={option.value} value={option.value} label={option.label} disabled={isDisabled(option.value)}>
            <OptionContent option={option} isPictured={isPictured} />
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

type OptionContentProps = {
    option: SelectOption;
    // Whether an option of the list has a picture, whose place the others keep empty.
    isPictured: boolean;
};

function OptionContent({ option, isPictured }: OptionContentProps) {
    if (!isPictured && !option.icon && !option.description) return option.label;
    return (
        <span className="flex min-w-0 items-center gap-2">
            {option.image ? (
                <img src={option.image} alt="" className="size-6 shrink-0 rounded-full object-cover" />
            ) : (
                isPictured && <span className="size-6 shrink-0" />
            )}
            {option.icon && <Icon name={option.icon} aria-hidden="true" className="size-4 shrink-0" />}
            <span className="flex min-w-0 flex-col">
                <span>{option.label}</span>
                {option.description && <span className="text-xs text-muted-foreground">{option.description}</span>}
            </span>
        </span>
    );
}

const hasPrefix = ({ affixes }: Choice) => !!(affixes?.prefix || affixes?.prefixIcon);

const hasSuffix = ({ affixes }: Choice) => !!(affixes?.suffix || affixes?.suffixIcon);

// Inside the control's box, as a text input's are. They aren't part of the select's value.
function Prefix({ choice }: { choice: Choice }) {
    if (!hasPrefix(choice)) return null;
    const { prefix, prefixIcon } = choice.affixes!;
    return (
        <InputGroupText className="shrink-0">
            {prefix && <bdi>{prefix}</bdi>}
            {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" />}
        </InputGroupText>
    );
}

function Suffix({ choice }: { choice: Choice }) {
    if (!hasSuffix(choice)) return null;
    const { suffix, suffixIcon } = choice.affixes!;
    return (
        <InputGroupText className="shrink-0">
            {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" />}
            {suffix && <bdi>{suffix}</bdi>}
        </InputGroupText>
    );
}
