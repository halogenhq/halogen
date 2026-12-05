import * as React from 'react';
import * as MenuPrimitive from '@ui-sdk/react/menu';
import { cn } from 'cn';
import { CheckIcon } from 'lucide-react';
import { useTranslator } from '@/lib/i18n';

function DropdownMenu({ ...props }: React.ComponentProps<typeof MenuPrimitive.Menu>) {
    const t = useTranslator();
    return <MenuPrimitive.Menu pendingAnnouncement={t('controls.pending')} {...props} />;
}

function DropdownMenuTrigger({ ...props }: React.ComponentProps<typeof MenuPrimitive.MenuTrigger>) {
    return <MenuPrimitive.MenuTrigger {...props} />;
}

function DropdownMenuContent({
    align = 'start',
    alignOffset = 0,
    side = 'bottom',
    sideOffset = 4,
    className,
    ...props
}: React.ComponentProps<typeof MenuPrimitive.MenuContent>) {
    return (
        <MenuPrimitive.MenuContent
            align={align}
            alignOffset={alignOffset}
            side={side}
            sideOffset={sideOffset}
            className={cn(
                'max-h-(--available-height) w-(--anchor-width) min-w-32 origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-xl border border-border bg-popover p-1 text-popover-foreground shadow-md duration-(--duration-base) outline-none data-[side=bottom]:slide-in-from-top-[2px] data-[side=left]:slide-in-from-right-[2px] data-[side=right]:slide-in-from-left-[2px] data-[side=top]:slide-in-from-bottom-[2px] data-open:animate-in data-open:fade-in-0 data-open:zoom-in-98 data-closed:animate-out data-closed:overflow-hidden data-closed:fade-out-0 data-closed:zoom-out-98',
                className,
            )}
            {...props}
        />
    );
}

function DropdownMenuGroup({ ...props }: React.ComponentProps<typeof MenuPrimitive.MenuGroup>) {
    return <MenuPrimitive.MenuGroup {...props} />;
}

function DropdownMenuLabel({
    className,
    inset,
    ...props
}: React.ComponentProps<typeof MenuPrimitive.MenuGroupLabel> & {
    inset?: boolean;
}) {
    return (
        <MenuPrimitive.MenuGroupLabel
            data-inset={inset}
            className={cn('px-2 py-1 text-xs font-medium text-muted-foreground data-inset:pl-8', className)}
            {...props}
        />
    );
}

function DropdownMenuItem({
    className,
    inset,
    variant = 'default',
    ...props
}: React.ComponentProps<typeof MenuPrimitive.MenuItem> & {
    inset?: boolean;
    variant?: 'default' | 'destructive';
}) {
    return (
        <MenuPrimitive.MenuItem
            data-inset={inset}
            data-variant={variant}
            className={cn(
                "group/dropdown-menu-item relative flex min-h-(--control-h) cursor-default items-center gap-2 rounded-md px-2 text-sm outline-hidden select-none data-[highlighted]:bg-inset data-[highlighted]:text-foreground not-data-[variant=destructive]:data-[highlighted]:**:text-foreground data-inset:pl-8 data-[variant=destructive]:text-danger-text data-[variant=destructive]:data-[highlighted]:bg-danger-subtle data-[variant=destructive]:data-[highlighted]:text-danger-text [&_svg]:text-muted-foreground data-[variant=destructive]:[&_svg]:text-current data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            {...props}
        />
    );
}

function DropdownMenuCheckboxItem({
    className,
    children,
    checked,
    inset,
    value,
    ...props
}: Omit<React.ComponentProps<typeof MenuPrimitive.MenuCheckboxItem>, 'children' | 'value'> & {
    children?: React.ReactNode;
    inset?: boolean;
    value?: string;
}) {
    const id = React.useId();

    return (
        <MenuPrimitive.MenuCheckboxItem
            value={value ?? id}
            data-inset={inset}
            className={cn(
                "relative flex min-h-(--control-h) cursor-default items-center gap-2 rounded-md pr-8 pl-2 text-sm outline-hidden select-none data-[highlighted]:bg-inset data-[highlighted]:text-foreground data-[highlighted]:**:text-foreground data-inset:pl-8 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            checked={checked}
            {...props}
        >
            <span className="pointer-events-none absolute right-2 flex items-center justify-center">
                <MenuPrimitive.MenuItemIndicator>
                    <CheckIcon />
                </MenuPrimitive.MenuItemIndicator>
            </span>
            {children}
        </MenuPrimitive.MenuCheckboxItem>
    );
}

function DropdownMenuRadioGroup({ ...props }: React.ComponentProps<typeof MenuPrimitive.MenuRadioGroup>) {
    return <MenuPrimitive.MenuRadioGroup {...props} />;
}

function DropdownMenuRadioItem({
    className,
    children,
    inset,
    ...props
}: Omit<React.ComponentProps<typeof MenuPrimitive.MenuRadioItem>, 'children'> & {
    children?: React.ReactNode;
    inset?: boolean;
}) {
    return (
        <MenuPrimitive.MenuRadioItem
            data-inset={inset}
            className={cn(
                "relative flex min-h-(--control-h) cursor-default items-center gap-2 rounded-md pr-8 pl-2 text-sm outline-hidden select-none data-[highlighted]:bg-inset data-[highlighted]:text-foreground data-[highlighted]:**:text-foreground data-inset:pl-8 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            {...props}
        >
            <span className="pointer-events-none absolute right-2 flex items-center justify-center">
                <MenuPrimitive.MenuItemIndicator>
                    <CheckIcon />
                </MenuPrimitive.MenuItemIndicator>
            </span>
            {children}
        </MenuPrimitive.MenuRadioItem>
    );
}

function DropdownMenuSeparator({ className, ...props }: React.ComponentProps<typeof MenuPrimitive.MenuSeparator>) {
    return <MenuPrimitive.MenuSeparator className={cn('-mx-1 my-1 h-px bg-border', className)} {...props} />;
}

export {
    DropdownMenu,
    DropdownMenuTrigger,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuItem,
    DropdownMenuCheckboxItem,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
};
