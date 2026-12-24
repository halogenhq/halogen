import type { ComponentProps } from 'react';
import { DialogContent } from '@/components/patterns/dialog';
import { Dialog } from '@/components/ui/dialog';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useCoversWindowBottom } from '@/hooks/use-covers-window-bottom';
import { cn } from '@/lib/cn';

// A body that scrolls cuts what its controls draw past its edges, such as their focus rings, so it reaches over the
// popup's padding and gaps. It is `relative` for the hidden text of its controls, which would make the popup scroll too.
export const SHEET_BODY = 'relative -my-1 min-h-0 flex-1 overflow-y-auto px-4 py-1';
export const DIALOG_BODY = cn(SHEET_BODY, '-mx-4 w-auto');

// On a phone the last button, which is the dialog's own, takes the first line, and the others share the next.
export const PHONE_FOOTER =
    'max-sm:flex-row max-sm:flex-wrap max-sm:*:grow max-sm:*:last:order-first max-sm:*:last:basis-full';

// Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
export function ResponsiveDialog(props: Omit<ComponentProps<typeof Dialog>, 'presentation'>) {
    const sheet = useIsBelow('sm');
    useCoversWindowBottom(sheet && props.open === true);
    return <Dialog presentation={sheet ? 'sheet' : 'dialog'} {...props} />;
}

export function ResponsiveDialogContent({ className, ...props }: ComponentProps<typeof DialogContent>) {
    return <DialogContent className={cn('responsive-dialog', className)} {...props} />;
}
