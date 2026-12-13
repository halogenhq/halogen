import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent } from '@/components/ui/dialog';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
export function ResponsiveDialog(props: Omit<ComponentProps<typeof Dialog>, 'presentation'>) {
    return <Dialog presentation={useIsBelow('sm') ? 'sheet' : 'dialog'} {...props} />;
}

export function ResponsiveDialogContent({
    className,
    children,
    showCloseButton = true,
    ...props
}: ComponentProps<typeof DialogContent>) {
    const t = useTranslator();
    return (
        <DialogContent
            data-halogen-modal=""
            className={cn('responsive-dialog modal', className)}
            showCloseButton={false}
            {...props}
        >
            {children}
            {/* Where the sheet's close sits, on a heading's first line. */}
            {showCloseButton && (
                <DialogClose
                    render={<Button variant="ghost" size="icon-sm" className="absolute end-3 top-3 hit-area" />}
                    aria-label={t('layout.close')}
                >
                    <XIcon aria-hidden="true" />
                </DialogClose>
            )}
        </DialogContent>
    );
}
