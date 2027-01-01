import { isBrowserClick } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { CommandItem } from '@/components/ui/command';
import { cn } from '@/lib/cn';

type Props = ComponentProps<typeof CommandItem> & {
    // Where the command leads, which makes it a link that the browser can open in a tab.
    href?: string;
};

// The registry keeps the room of its check on every row, which would hold the details off the row's end.
export function CommandRow({ className, href, onSelect, ...props }: Props) {
    return (
        <CommandItem
            className={cn(
                'min-h-9 gap-3 px-3 pointer-coarse:min-h-11 [&>svg:first-child]:text-muted-foreground not-data-[checked=true]:[&>svg:last-child]:hidden',
                className,
            )}
            render={href === undefined ? undefined : <a href={href} tabIndex={-1} />}
            onSelect={(event, details) => {
                if (href !== undefined && isBrowserClick(event)) return;
                event.preventDefault();
                return onSelect?.(event, details);
            }}
            {...props}
        />
    );
}
