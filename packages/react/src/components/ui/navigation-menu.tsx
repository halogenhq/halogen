import * as React from 'react';
import * as NavigationMenuPrimitive from '@ui-sdk/react/navigation-menu';
import { cva } from 'class-variance-authority';
import { cn } from 'cn';
import { ChevronDownIcon } from 'lucide-react';

function NavigationMenu({
    align = 'start',
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenu>, 'children'> & {
    children?: React.ReactNode;
} & Pick<React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuViewport>, 'align'>) {
    return (
        <NavigationMenuPrimitive.NavigationMenu
            className={cn('group/navigation-menu relative flex max-w-max flex-1 items-center', className)}
            {...props}
        >
            {children}
            <NavigationMenuPositioner align={align} />
        </NavigationMenuPrimitive.NavigationMenu>
    );
}

function NavigationMenuList({
    className,
    ...props
}: React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuList>) {
    return (
        <NavigationMenuPrimitive.NavigationMenuList
            className={cn('group flex flex-1 list-none items-center gap-1', className)}
            {...props}
        />
    );
}

function NavigationMenuItem({
    className,
    ...props
}: React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuItem>) {
    return <NavigationMenuPrimitive.NavigationMenuItem className={cn('relative', className)} {...props} />;
}

const navigationMenuTriggerStyle = cva(
    'group/navigation-menu-trigger inline-flex h-(--control-h) w-max items-center justify-center gap-2 rounded-lg px-2.5 text-sm font-medium transition-colors duration-(--duration-fast) outline-none hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 data-current:bg-muted data-open:bg-muted/50 data-open:hover:bg-muted [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground data-current:[&_svg]:text-primary-text',
);

function NavigationMenuTrigger({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuTrigger>, 'children'> & {
    children?: React.ReactNode;
}) {
    return (
        <NavigationMenuPrimitive.NavigationMenuTrigger
            className={cn(navigationMenuTriggerStyle(), className)}
            {...props}
        >
            {children}
            <ChevronDownIcon
                className="size-3 transition-transform duration-(--duration-base) group-data-open/navigation-menu-trigger:rotate-180"
                aria-hidden="true"
            />
        </NavigationMenuPrimitive.NavigationMenuTrigger>
    );
}

function NavigationMenuContent({
    className,
    ...props
}: React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuContent>) {
    return (
        <NavigationMenuPrimitive.NavigationMenuContent
            className={cn(
                'h-full w-auto p-1 ease-(--ease-out) data-[motion=from-end]:slide-in-from-end-52 data-[motion=from-start]:slide-in-from-start-52 data-[motion=to-end]:slide-out-to-end-52 data-[motion=to-start]:slide-out-to-start-52 data-[motion^=from-]:animate-in data-[motion^=from-]:fade-in data-[motion^=to-]:animate-out data-[motion^=to-]:fade-out',
                className,
            )}
            {...props}
        />
    );
}

// UI SDK renders every content into one viewport, which moves to the open trigger and takes the content's size.
function NavigationMenuPositioner({
    className,
    side = 'bottom',
    sideOffset = 8,
    align = 'start',
    alignOffset = 0,
    ...props
}: React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuViewport>) {
    return (
        <NavigationMenuPrimitive.NavigationMenuViewport
            side={side}
            sideOffset={sideOffset}
            align={align}
            alignOffset={alignOffset}
            className={cn(
                'relative h-(--viewport-height) w-(--viewport-width) max-w-(--available-width) origin-(--transform-origin) overflow-hidden rounded-lg bg-popover text-popover-foreground shadow-md ring-1 ring-foreground/10 transition-[opacity,transform,width,height,scale,translate] duration-(--duration-slow) ease-(--ease-out) outline-none data-ending-style:scale-90 data-ending-style:opacity-0 data-ending-style:duration-(--duration-fast) data-starting-style:scale-90 data-starting-style:opacity-0 motion-reduce:transition-none',
                className,
            )}
            {...props}
        />
    );
}

function NavigationMenuLink({
    className,
    ...props
}: React.ComponentProps<typeof NavigationMenuPrimitive.NavigationMenuLink>) {
    return (
        <NavigationMenuPrimitive.NavigationMenuLink
            className={cn(
                'flex min-h-(--nav-item-h) items-center gap-2 rounded-md px-2 text-sm transition-colors duration-(--duration-fast) outline-none hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring data-current:bg-muted data-current:font-medium [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground data-current:[&_svg]:text-primary-text',
                className,
            )}
            {...props}
        />
    );
}

export {
    NavigationMenu,
    NavigationMenuContent,
    NavigationMenuItem,
    NavigationMenuLink,
    NavigationMenuList,
    NavigationMenuTrigger,
    navigationMenuTriggerStyle,
};
