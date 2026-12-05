import * as React from 'react';
import * as AlertDialogPrimitive from '@ui-sdk/react/alert-dialog';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { DialogFooter, DialogHandle, DialogHeader, dialogSurface } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';

// An alert dialog is always modal: it makes the page behind it inert, as `ui/dialog` describes, never presents as a
// sheet, and only its own buttons close it.

function AlertDialog({ ...props }: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialog>) {
    const t = useTranslator();
    return <AlertDialogPrimitive.AlertDialog pendingAnnouncement={t('controls.pending')} {...props} />;
}

function AlertDialogOverlay({
    className,
    ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogBackdrop>) {
    return (
        <AlertDialogPrimitive.AlertDialogBackdrop
            className={cn(
                'fixed inset-0 bg-overlay duration-(--duration-slow) data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards',
                className,
            )}
            {...props}
        />
    );
}

/** The alert dialog's surface, which is the dialog's: a bottom drawer below `sm`, a dialog from it up. */
function AlertDialogContent({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogContent>, 'children'> & {
    children?: React.ReactNode;
}) {
    return (
        <>
            <AlertDialogOverlay />
            <AlertDialogPrimitive.AlertDialogContent className={cn(dialogSurface, className)} {...props}>
                <DialogHandle />
                {children}
            </AlertDialogPrimitive.AlertDialogContent>
        </>
    );
}

function AlertDialogHeader({ ...props }: React.ComponentProps<'div'>) {
    return <DialogHeader data-slot="alert-dialog-header" {...props} />;
}

function AlertDialogFooter({ ...props }: React.ComponentProps<'div'>) {
    return <DialogFooter data-slot="alert-dialog-footer" {...props} />;
}

function AlertDialogTitle({ className, ...props }: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogTitle>) {
    return (
        <AlertDialogPrimitive.AlertDialogTitle
            className={cn('font-heading text-base leading-6 font-semibold tracking-[-0.01em]', className)}
            {...props}
        />
    );
}

function AlertDialogDescription({
    className,
    ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogDescription>) {
    return (
        <AlertDialogPrimitive.AlertDialogDescription
            className={cn(
                'text-sm text-pretty text-muted-foreground *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground',
                className,
            )}
            {...props}
        />
    );
}

function AlertDialogAction({ className, ...props }: React.ComponentProps<typeof Button>) {
    return <Button data-slot="alert-dialog-action" className={cn(className)} {...props} />;
}

function AlertDialogCancel({
    className,
    variant = 'outline',
    size = 'default',
    ...props
}: React.ComponentProps<typeof AlertDialogPrimitive.AlertDialogClose> &
    Pick<React.ComponentProps<typeof Button>, 'variant' | 'size'>) {
    return (
        <AlertDialogPrimitive.AlertDialogClose
            className={cn(className)}
            render={<Button variant={variant} size={size} />}
            {...props}
        />
    );
}

export {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
};
