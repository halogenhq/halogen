import * as React from 'react';
import * as ComboboxPrimitive from '@ui-sdk/react/combobox';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { useTranslator } from '@/lib/i18n';
import { ChevronDownIcon, XIcon, CheckIcon } from 'lucide-react';

// What UI SDK announces, in the panel's language: the results as typing pauses, a removed chip and a pending change.
function Combobox<T = string, Multiple extends boolean | undefined = false>(
    props: ComboboxPrimitive.ComboboxProps<T, Multiple>,
) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    return (
        <ComboboxPrimitive.Combobox<T, Multiple>
            pendingAnnouncement={t('controls.pending')}
            announcement={announcement}
            {...props}
        />
    );
}

function ComboboxValue({
    children,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxValue>, 'children'> & {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    children?: React.ReactNode | ((value: any) => React.ReactNode);
}) {
    return (
        <ComboboxPrimitive.ComboboxValue {...props}>
            {typeof children === 'function' ? (state) => children(state.value) : children}
        </ComboboxPrimitive.ComboboxValue>
    );
}

function ComboboxTrigger({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxTrigger>, 'children'> & {
    children?: React.ReactNode;
}) {
    return (
        <ComboboxPrimitive.ComboboxTrigger className={cn("[&_svg:not([class*='size-'])]:size-4", className)} {...props}>
            {children}
            <ChevronDownIcon className="pointer-events-none size-4 text-muted-foreground" />
        </ComboboxPrimitive.ComboboxTrigger>
    );
}

function ComboboxClear({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxClear>) {
    const t = useTranslator();
    return (
        <ComboboxPrimitive.ComboboxClear
            render={<InputGroupButton variant="ghost" size="icon-xs" />}
            aria-label={t('actions.clear')}
            className={cn(className)}
            {...props}
        >
            <XIcon className="pointer-events-none" />
        </ComboboxPrimitive.ComboboxClear>
    );
}

function ComboboxInput({
    className,
    children,
    disabled = false,
    showTrigger = true,
    showClear = false,
    ...props
}: React.ComponentProps<typeof ComboboxPrimitive.ComboboxInput> & {
    children?: React.ReactNode;
    showTrigger?: boolean;
    showClear?: boolean;
}) {
    const t = useTranslator();
    return (
        <InputGroup className={cn('w-auto', className)}>
            <ComboboxPrimitive.ComboboxInput
                disabled={disabled}
                render={
                    <input
                        data-slot="input-group-control"
                        className="h-full w-full min-w-0 flex-1 rounded-none border-0 bg-transparent px-2.5 py-1 text-sm shadow-none ring-0 outline-none placeholder:text-muted-foreground pointer-coarse:text-base focus-visible:ring-0 disabled:pointer-events-none disabled:cursor-not-allowed disabled:bg-transparent disabled:text-muted-foreground aria-invalid:ring-0"
                    />
                }
                {...props}
            />
            <InputGroupAddon align="inline-end">
                {showTrigger && (
                    <ComboboxPrimitive.ComboboxTrigger
                        render={<InputGroupButton size="icon-xs" variant="ghost" />}
                        aria-label={t('forms.fields.select.show_options')}
                        className="group-has-data-[slot=combobox-clear]/input-group:hidden data-pressed:bg-transparent [&_svg:not([class*='size-'])]:size-4"
                        disabled={disabled}
                    >
                        <ChevronDownIcon className="pointer-events-none size-4 text-muted-foreground" />
                    </ComboboxPrimitive.ComboboxTrigger>
                )}
                {showClear && <ComboboxClear disabled={disabled} />}
            </InputGroupAddon>
            {children}
        </InputGroup>
    );
}

function ComboboxContent({
    className,
    side = 'bottom',
    sideOffset = 6,
    align = 'start',
    alignOffset = 0,
    anchor,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxContent>, 'anchor'> & {
    anchor?:
        | React.ComponentProps<typeof ComboboxPrimitive.ComboboxContent>['anchor']
        | React.RefObject<HTMLElement | null>;
}) {
    return (
        <ComboboxPrimitive.ComboboxContent
            side={side}
            sideOffset={sideOffset}
            align={align}
            alignOffset={alignOffset}
            anchor={typeof anchor === 'object' && anchor !== null && 'current' in anchor ? anchor.current : anchor}
            data-chips={!!anchor}
            className={cn(
                'group/combobox-content relative max-h-(--available-height) w-(--anchor-width) max-w-(--available-width) min-w-[calc(var(--anchor-width)+--spacing(7))] origin-(--transform-origin) overflow-hidden rounded-xl border border-border bg-popover text-popover-foreground shadow-md duration-(--duration-base) data-[chips=true]:min-w-(--anchor-width) data-[side=bottom]:slide-in-from-top-[2px] data-[side=left]:slide-in-from-right-[2px] data-[side=right]:slide-in-from-left-[2px] data-[side=top]:slide-in-from-bottom-[2px] *:data-[slot=input-group]:m-1 *:data-[slot=input-group]:mb-0 *:data-[slot=input-group]:h-(--control-h) *:data-[slot=input-group]:border-input-border *:data-[slot=input-group]:bg-input *:data-[slot=input-group]:shadow-none data-open:animate-in data-open:fade-in-0 data-open:zoom-in-98 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-98',
                className,
            )}
            {...props}
        />
    );
}

function ComboboxList({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxList>, 'children'> & {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    children?: React.ReactNode | ((item: any, index: number) => React.ReactNode);
}) {
    return (
        <ComboboxPrimitive.ComboboxList
            className={cn(
                'no-scrollbar [--available-height:inherit] max-h-[min(calc(--spacing(72)---spacing(9)),calc(var(--available-height)---spacing(9)))] scroll-py-1 overflow-y-auto overscroll-contain p-1 data-empty:p-0',
                className,
            )}
            {...props}
        >
            {typeof children === 'function'
                ? (state) => state.items.map((item, index) => children(item, index))
                : children}
        </ComboboxPrimitive.ComboboxList>
    );
}

function ComboboxItem({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxItem>, 'children'> & {
    children?: React.ReactNode;
}) {
    return (
        <ComboboxPrimitive.ComboboxItem
            className={cn(
                "relative flex min-h-(--control-h) w-full cursor-default items-center gap-2 rounded-md pr-8 pl-2 text-sm outline-hidden select-none data-[highlighted]:bg-inset data-[highlighted]:text-foreground data-[highlighted]:**:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            {...props}
        >
            {children}
            <ComboboxPrimitive.ComboboxItemIndicator className="pointer-events-none absolute right-2 flex size-4 items-center justify-center">
                <CheckIcon className="pointer-events-none" />
            </ComboboxPrimitive.ComboboxItemIndicator>
        </ComboboxPrimitive.ComboboxItem>
    );
}

function ComboboxGroup({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxGroup>) {
    return <ComboboxPrimitive.ComboboxGroup className={className} {...props} />;
}

function ComboboxLabel({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxGroupLabel>) {
    return (
        <ComboboxPrimitive.ComboboxGroupLabel
            className={cn('px-2 py-1 text-xs font-medium text-muted-foreground', className)}
            {...props}
        />
    );
}

function ComboboxEmpty({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxEmpty>) {
    return (
        <ComboboxPrimitive.ComboboxEmpty
            className={cn(
                'hidden w-full justify-center py-2 text-center text-sm text-muted-foreground group-data-empty/combobox-content:flex',
                className,
            )}
            {...props}
        />
    );
}

function ComboboxChips({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxChips>) {
    return (
        <ComboboxPrimitive.ComboboxChips
            className={cn(
                'flex min-h-(--control-h) flex-wrap items-center gap-1 rounded-lg border border-input-border bg-input bg-clip-padding px-2.5 py-1 text-sm transition-[color,border-color,box-shadow] duration-(--duration-fast) hover:border-border-strong focus-within:border-ring focus-within:ring-1 focus-within:ring-ring has-aria-invalid:border-danger has-aria-invalid:focus-within:ring-danger has-data-[slot=combobox-chip]:px-1',
                className,
            )}
            {...props}
        />
    );
}

function ComboboxChip({
    className,
    children,
    showRemove = true,
    removeLabel,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxChip>, 'children'> & {
    children?: React.ReactNode;
} & {
    showRemove?: boolean;
    removeLabel: string;
}) {
    return (
        <ComboboxPrimitive.ComboboxChip
            className={cn(
                'flex h-5.5 w-fit items-center justify-center gap-1 rounded-sm border border-border bg-card px-1.5 text-xs font-medium whitespace-nowrap text-foreground has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50 has-data-[slot=combobox-chip-remove]:pr-0',
                className,
            )}
            {...props}
        >
            {children}
            {showRemove && (
                <ComboboxPrimitive.ComboboxChipRemove
                    render={<Button variant="ghost" size="icon-xs" />}
                    className="-ml-1 text-muted-foreground hover:text-foreground"
                    aria-label={removeLabel}
                >
                    <XIcon className="pointer-events-none" />
                </ComboboxPrimitive.ComboboxChipRemove>
            )}
        </ComboboxPrimitive.ComboboxChip>
    );
}

function ComboboxChipsInput({ className, ...props }: React.ComponentProps<typeof ComboboxPrimitive.ComboboxInput>) {
    return (
        <ComboboxPrimitive.ComboboxInput
            className={cn('min-w-16 flex-1 bg-transparent outline-none pointer-coarse:text-base', className)}
            {...props}
        />
    );
}

function useComboboxAnchor() {
    return React.useRef<HTMLDivElement | null>(null);
}

export {
    Combobox,
    ComboboxInput,
    ComboboxContent,
    ComboboxList,
    ComboboxItem,
    ComboboxGroup,
    ComboboxLabel,
    ComboboxEmpty,
    ComboboxChips,
    ComboboxChip,
    ComboboxChipsInput,
    ComboboxTrigger,
    ComboboxValue,
    useComboboxAnchor,
};
