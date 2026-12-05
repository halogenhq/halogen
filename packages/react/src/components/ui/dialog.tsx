import * as React from 'react';
import { Dialog as DialogPrimitive } from '@base-ui/react/dialog';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { XIcon } from 'lucide-react';

// A modal dialog holds the focus and leaves the page behind it inert: Base UI's `modal` default traps Tab between
// guards at each end of the popup, hides the rest of the document from assistive technology and blocks its pointer.

function Dialog({ ...props }: DialogPrimitive.Root.Props) {
    return <DialogPrimitive.Root data-slot="dialog" {...props} />;
}

function DialogPortal({ ...props }: DialogPrimitive.Portal.Props) {
    return <DialogPrimitive.Portal data-slot="dialog-portal" {...props} />;
}

function DialogOverlay({ className, ...props }: DialogPrimitive.Backdrop.Props) {
    return (
        <DialogPrimitive.Backdrop
            data-slot="dialog-overlay"
            className={cn(
                'fixed inset-0 isolate z-50 bg-overlay duration-(--duration-slow) data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0',
                className,
            )}
            {...props}
        />
    );
}

/**
 * The dialog's surface: from `sm` up, a dialog 14 vh from the top; below it, a bottom drawer with a grab handle, as wide
 * as the window and at most 88 % of its dynamic height, above the safe area.
 */
const dialogSurface = cn(
    'fixed z-50 flex w-full flex-col gap-4 overflow-y-auto border-border bg-popover p-4 text-sm text-popover-foreground shadow-lg outline-none data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0',
    'inset-x-0 bottom-0 max-h-[88dvh] rounded-t-2xl border-t pt-2 pb-[calc(1rem+env(safe-area-inset-bottom))] duration-(--duration-slow) ease-out data-open:slide-in-from-bottom data-closed:slide-out-to-bottom',
    'sm:inset-x-auto sm:top-[14dvh] sm:bottom-auto sm:left-1/2 sm:max-h-[80dvh] sm:max-w-md sm:-translate-x-1/2 sm:rounded-xl sm:border sm:pt-4 sm:pb-4 sm:data-open:slide-in-from-bottom-1 sm:data-open:zoom-in-98 sm:data-closed:slide-out-to-bottom-0 sm:data-closed:zoom-out-98',
);

/** The drawer's grab handle, below `sm`. */
function DialogHandle() {
    return <div aria-hidden className="mx-auto h-1 w-9 shrink-0 rounded-full bg-border-strong sm:hidden" />;
}

function DialogContent({
    className,
    children,
    showCloseButton = true,
    ...props
}: DialogPrimitive.Popup.Props & {
    showCloseButton?: boolean;
}) {
    const t = useTranslator();
    return (
        <DialogPortal>
            <DialogOverlay />
            <DialogPrimitive.Popup data-slot="dialog-content" className={cn(dialogSurface, className)} {...props}>
                <DialogHandle />
                {children}
                {showCloseButton && (
                    <DialogPrimitive.Close
                        data-slot="dialog-close"
                        render={<Button variant="ghost" className="absolute top-2 right-2" size="icon-sm" />}
                    >
                        <XIcon />
                        <span className="sr-only">{t('layout.close')}</span>
                    </DialogPrimitive.Close>
                )}
            </DialogPrimitive.Popup>
        </DialogPortal>
    );
}

function DialogHeader({ className, ...props }: React.ComponentProps<'div'>) {
    return <div data-slot="dialog-header" className={cn('flex flex-col gap-1.5', className)} {...props} />;
}

/**
 * The actions under the dialog, on the chrome tone and right-aligned with the primary last; in the drawer, they share
 * its width equally.
 */
function DialogFooter({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            data-slot="dialog-footer"
            className={cn(
                '-mx-4 mt-auto -mb-[calc(1rem+env(safe-area-inset-bottom))] grid auto-cols-fr grid-flow-col gap-2 border-t bg-background px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))] sm:-mb-4 sm:flex sm:justify-end sm:rounded-b-xl sm:pb-3',
                className,
            )}
            {...props}
        />
    );
}

function DialogTitle({ className, ...props }: DialogPrimitive.Title.Props) {
    return (
        <DialogPrimitive.Title
            data-slot="dialog-title"
            className={cn('font-heading text-base leading-6 font-semibold tracking-[-0.01em]', className)}
            {...props}
        />
    );
}

function DialogDescription({ className, ...props }: DialogPrimitive.Description.Props) {
    return (
        <DialogPrimitive.Description
            data-slot="dialog-description"
            className={cn(
                'text-sm text-muted-foreground *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground',
                className,
            )}
            {...props}
        />
    );
}

export {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHandle,
    DialogHeader,
    DialogTitle,
    dialogSurface,
};
