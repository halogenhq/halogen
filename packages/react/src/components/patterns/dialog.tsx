import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Button } from '@/components/patterns/button';
import { DialogClose, DialogContent as RegistryDialogContent } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';

// The registry's close button says "Close" in English, so this one takes the panel's language.
export function DialogContent({
    children,
    showCloseButton = true,
    ...props
}: ComponentProps<typeof RegistryDialogContent>) {
    const t = useTranslator();
    return (
        <RegistryDialogContent data-halogen-modal="" showCloseButton={false} {...props}>
            {children}
            {/* Where the sheet's close sits, on a heading's first line. */}
            {showCloseButton && (
                <DialogClose
                    render={<Button variant="ghost" iconOnly size="sm" className="absolute end-3 top-3 hit-area" />}
                    aria-label={t('layout.close')}
                >
                    <XIcon aria-hidden="true" />
                </DialogClose>
            )}
        </RegistryDialogContent>
    );
}
