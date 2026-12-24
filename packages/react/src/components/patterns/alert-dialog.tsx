import { colorClass } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { Button, type ButtonProps } from '@/components/patterns/button';
import {
    AlertDialogCancel as RegistryAlertDialogCancel,
    AlertDialogContent as RegistryAlertDialogContent,
} from '@/components/ui/alert-dialog';
import { cn } from '@/lib/cn';

const PHONE_SHEET = [
    'max-sm:inset-x-0 max-sm:top-auto max-sm:bottom-0 max-sm:max-h-[88dvh] max-sm:max-w-none! max-sm:translate-none!',
    'max-sm:overflow-y-auto max-sm:rounded-t-2xl max-sm:rounded-b-none',
    'max-sm:pb-[calc(--spacing(4)+env(safe-area-inset-bottom))]',
    'max-sm:data-closed:slide-out-to-bottom max-sm:data-closed:zoom-out-100',
    'max-sm:data-open:slide-in-from-bottom max-sm:data-open:zoom-in-100',
];

// A record's or an item's name breaks in the question and in the answer, rather than widen the dialog.
const CONTENT = 'grid-cols-[minmax(0,1fr)] wrap-break-word *:min-w-0';
const ANSWER = 'h-auto min-h-8 min-w-0 shrink py-1 whitespace-normal';

// Centred in the window from `sm` up, and at the bottom of a phone's, as a form's dialog is there.
export function AlertDialogContent({ className, ...props }: ComponentProps<typeof RegistryAlertDialogContent>) {
    return (
        <RegistryAlertDialogContent data-halogen-modal="" className={cn(PHONE_SHEET, CONTENT, className)} {...props} />
    );
}

// An alert dialog's two answers as the panel's buttons. They sit apart from `Button`, whose pages load no dialog. One
// that destroys is filled, as a danger action's is, since it's the dialog's one answer.
export function AlertDialogAction({ variant, className, ...props }: ButtonProps) {
    const destroys = variant === 'destructive';
    return (
        <Button
            data-slot="alert-dialog-action"
            variant={destroys ? undefined : variant}
            className={cn(ANSWER, destroys && colorClass('danger', 'solid'), className)}
            {...props}
        />
    );
}

export function AlertDialogCancel(props: Omit<ComponentProps<typeof RegistryAlertDialogCancel>, 'variant' | 'size'>) {
    return <RegistryAlertDialogCancel render={<Button variant="outline" />} {...props} />;
}
