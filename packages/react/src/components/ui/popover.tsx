import * as React from 'react';
import {
    PopoverContent as PopoverContentPrimitive,
    Popover as PopoverPrimitive,
    PopoverTrigger as PopoverTriggerPrimitive,
} from '@ui-sdk/react/popover';
import { cn } from 'cn';

function Popover({ ...props }: React.ComponentProps<typeof PopoverPrimitive>) {
    return <PopoverPrimitive {...props} />;
}

function PopoverTrigger({ ...props }: React.ComponentProps<typeof PopoverTriggerPrimitive>) {
    return <PopoverTriggerPrimitive {...props} />;
}

function PopoverContent({
    className,
    align = 'center',
    alignOffset = 0,
    side = 'bottom',
    sideOffset = 4,
    ...props
}: React.ComponentProps<typeof PopoverContentPrimitive>) {
    return (
        <PopoverContentPrimitive
            align={align}
            alignOffset={alignOffset}
            side={side}
            sideOffset={sideOffset}
            className={cn(
                'flex w-72 origin-(--transform-origin) flex-col gap-2.5 rounded-xl border border-border bg-popover p-2.5 text-sm text-popover-foreground shadow-md outline-hidden duration-(--duration-base) data-[side=bottom]:slide-in-from-top-[2px] data-[side=left]:slide-in-from-right-[2px] data-[side=right]:slide-in-from-left-[2px] data-[side=top]:slide-in-from-bottom-[2px] data-open:animate-in data-open:fade-in-0 data-open:zoom-in-98 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-98',
                className,
            )}
            {...props}
        />
    );
}

export { Popover, PopoverContent, PopoverTrigger };
