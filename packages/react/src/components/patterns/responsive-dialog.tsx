import type { ComponentProps } from 'react';
import { DialogContent } from '@/components/patterns/dialog';
import { Dialog } from '@/components/ui/dialog';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

// Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
export function ResponsiveDialog(props: Omit<ComponentProps<typeof Dialog>, 'presentation'>) {
    return <Dialog presentation={useIsBelow('sm') ? 'sheet' : 'dialog'} {...props} />;
}

export function ResponsiveDialogContent({ className, ...props }: ComponentProps<typeof DialogContent>) {
    return <DialogContent className={cn('responsive-dialog modal', className)} {...props} />;
}
