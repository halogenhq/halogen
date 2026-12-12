import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent } from '@/components/ui/dialog';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** A dialog centred in the window from `sm` up, and a bottom sheet below it, decided each time it opens. */
export function ResponsiveDialog(props: Omit<ComponentProps<typeof Dialog>, 'presentation'>) {
    return <Dialog presentation={useIsBelow('sm') ? 'sheet' : 'dialog'} {...props} />;
}

/** The responsive dialog's content, with its close button worded in the panel's language. */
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
            className={cn('responsive-dialog', className)}
            showCloseButton={false}
            {...props}
        >
            {children}
            {showCloseButton && (
                <DialogClose
                    render={<Button variant="ghost" size="icon-sm" className="absolute end-2 top-2" />}
                    aria-label={t('layout.close')}
                >
                    <XIcon aria-hidden="true" />
                </DialogClose>
            )}
        </DialogContent>
    );
}
