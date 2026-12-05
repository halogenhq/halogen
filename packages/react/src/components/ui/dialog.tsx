import * as React from 'react';
import * as DialogPrimitive from '@ui-sdk/react/dialog';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { useIsMobile } from '@/hooks/use-mobile';
import { useTranslator } from '@/lib/i18n';
import { XIcon } from 'lucide-react';

// A modal dialog makes the rest of the page inert and locks its scrolling, which UI SDK's `modal` default does through
// the top layer, so focus stays inside without guards. Below `sm` the dialog presents as UI SDK's sheet whatever the
// pointer, because Precision's drawer is a rule of width (D45), where `presentation="auto"` asks for a touch screen.

function Dialog({ ...props }: React.ComponentProps<typeof DialogPrimitive.Dialog>) {
    const t = useTranslator();
    const isNarrow = useIsMobile('sm');
    return (
        <DialogPrimitive.Dialog
            presentation={isNarrow ? 'sheet' : 'dialog'}
            pendingAnnouncement={t('controls.pending')}
            {...props}
        />
    );
}

function DialogOverlay({ className, ...props }: React.ComponentProps<typeof DialogPrimitive.DialogBackdrop>) {
    return (
        <DialogPrimitive.DialogBackdrop
            className={cn(
                'fixed inset-0 bg-overlay duration-(--duration-slow) data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards',
                className,
            )}
            {...props}
        />
    );
}

/**
 * The dialog's surface: from `sm` up, a dialog 14 vh from the top; below it, a bottom drawer with a grab handle, as wide
 * as the window and at most 88 % of its dynamic height, above the safe area. A dialog presents as UI SDK's sheet there,
 * which places and moves it; an alert dialog, which never does, places itself at the bottom. That drawer placement
 * is held below `sm`, since its `:not()` outweighs the `sm:` placement that would otherwise undo it.
 */
const dialogSurface = cn(
    'flex w-full flex-col gap-4 overflow-y-auto border-border bg-popover p-4 text-sm text-popover-foreground shadow-lg outline-none data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards',
    'max-h-[88dvh] rounded-t-2xl border-t pt-2 pb-[calc(1rem+env(safe-area-inset-bottom))] duration-(--duration-slow) ease-out',
    'not-data-[presentation=sheet]:fixed max-sm:not-data-[presentation=sheet]:inset-x-0 max-sm:not-data-[presentation=sheet]:top-auto max-sm:not-data-[presentation=sheet]:bottom-0 max-sm:not-data-[presentation=sheet]:data-open:slide-in-from-bottom max-sm:not-data-[presentation=sheet]:data-closed:slide-out-to-bottom',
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
}: Omit<React.ComponentProps<typeof DialogPrimitive.DialogContent>, 'children'> & {
    children?: React.ReactNode;
    showCloseButton?: boolean;
}) {
    const t = useTranslator();
    return (
        <>
            <DialogOverlay />
            <DialogPrimitive.DialogContent className={cn(dialogSurface, className)} {...props}>
                <DialogHandle />
                {children}
                {showCloseButton && (
                    <DialogPrimitive.DialogClose
                        render={<Button variant="ghost" className="absolute top-2 right-2" size="icon-sm" />}
                    >
                        <XIcon />
                        <span className="sr-only">{t('layout.close')}</span>
                    </DialogPrimitive.DialogClose>
                )}
            </DialogPrimitive.DialogContent>
        </>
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

function DialogTitle({ className, ...props }: React.ComponentProps<typeof DialogPrimitive.DialogTitle>) {
    return (
        <DialogPrimitive.DialogTitle
            className={cn('font-heading text-base leading-6 font-semibold tracking-[-0.01em]', className)}
            {...props}
        />
    );
}

function DialogDescription({ className, ...props }: React.ComponentProps<typeof DialogPrimitive.DialogDescription>) {
    return (
        <DialogPrimitive.DialogDescription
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
