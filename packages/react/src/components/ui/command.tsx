import * as React from 'react';
import * as CommandPrimitive from '@ui-sdk/react/command';
import { cn } from 'cn';

import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { useTranslator } from '@/lib/i18n';
import { SearchIcon, CheckIcon } from 'lucide-react';

function Command({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.Command>) {
    const t = useTranslator();
    const announcement = useListAnnouncement();
    return (
        <CommandPrimitive.Command
            pendingAnnouncement={t('controls.pending')}
            announcement={announcement}
            className={cn(
                'flex size-full flex-col overflow-hidden rounded-xl! bg-popover p-1 text-popover-foreground',
                className,
            )}
            {...props}
        />
    );
}

function CommandDialog({
    title,
    description,
    children,
    className,
    showCloseButton = false,
    ...props
}: Omit<React.ComponentProps<typeof Dialog>, 'children'> & {
    title: string;
    description: string;
    className?: string;
    showCloseButton?: boolean;
    children: React.ReactNode;
}) {
    return (
        <Dialog {...props}>
            <DialogContent
                className={cn('gap-0 overflow-hidden p-0 sm:pt-0 sm:pb-0', className)}
                showCloseButton={showCloseButton}
            >
                <DialogHeader className="sr-only">
                    <DialogTitle>{title}</DialogTitle>
                    <DialogDescription>{description}</DialogDescription>
                </DialogHeader>
                {children}
            </DialogContent>
        </Dialog>
    );
}

function CommandInput({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.CommandInput>) {
    return (
        <div data-slot="command-input-wrapper" className="p-1 pb-0">
            <div className="flex h-(--control-h) items-center gap-2 rounded-lg border border-input-border bg-input px-2 transition-[border-color,box-shadow] duration-(--duration-fast) has-focus-visible:border-ring has-focus-visible:ring-1 has-focus-visible:ring-ring">
                <SearchIcon className="size-4 shrink-0 text-muted-foreground" />
                <CommandPrimitive.CommandInput
                    aria-label={props.placeholder}
                    className={cn(
                        'w-full bg-transparent text-sm outline-hidden placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50',
                        className,
                    )}
                    {...props}
                />
            </div>
        </div>
    );
}

function CommandList({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.CommandList>) {
    return (
        <CommandPrimitive.CommandList
            className={cn(
                'no-scrollbar max-h-72 scroll-py-1 overflow-x-hidden overflow-y-auto outline-none',
                className,
            )}
            {...props}
        />
    );
}

function CommandEmpty({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.CommandEmpty>) {
    return (
        <CommandPrimitive.CommandEmpty
            className={cn('py-6 text-center text-sm text-muted-foreground not-data-empty:py-0', className)}
            {...props}
        />
    );
}

function CommandGroup({
    className,
    heading,
    children,
    ...props
}: Omit<React.ComponentProps<typeof CommandPrimitive.CommandGroup>, 'children'> & {
    children?: React.ReactNode;
} & {
    heading?: React.ReactNode;
}) {
    return (
        <CommandPrimitive.CommandGroup className={cn('overflow-hidden p-1 text-foreground', className)} {...props}>
            {heading && (
                <CommandPrimitive.CommandGroupLabel className="px-2 py-1.5 text-xs font-medium text-muted-foreground">
                    {heading}
                </CommandPrimitive.CommandGroupLabel>
            )}
            {children}
        </CommandPrimitive.CommandGroup>
    );
}

function CommandItem({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof CommandPrimitive.CommandItem>, 'children'> & {
    children?: React.ReactNode;
}) {
    return (
        <CommandPrimitive.CommandItem
            className={cn(
                "group/command-item relative flex min-h-(--control-h) cursor-default items-center gap-2 rounded-md px-2 text-sm outline-hidden select-none data-[highlighted]:bg-inset data-[highlighted]:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg]:text-muted-foreground [&_svg:not([class*='size-'])]:size-4 data-[highlighted]:*:[svg]:text-foreground",
                className,
            )}
            {...props}
        >
            {children}
            <CheckIcon className="ml-auto opacity-0 group-has-data-[slot=command-shortcut]/command-item:hidden group-data-[checked=true]/command-item:opacity-100" />
        </CommandPrimitive.CommandItem>
    );
}

function CommandShortcut({ className, ...props }: React.ComponentProps<typeof CommandPrimitive.CommandShortcut>) {
    return (
        <CommandPrimitive.CommandShortcut
            className={cn(
                'ml-auto text-xs text-muted-foreground group-data-[highlighted]/command-item:text-foreground',
                className,
            )}
            {...props}
        />
    );
}

export { Command, CommandDialog, CommandInput, CommandList, CommandEmpty, CommandGroup, CommandItem, CommandShortcut };
