import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Button } from '@/components/ui/button';
import { SheetClose, SheetContent as RegistrySheetContent } from '@/components/ui/sheet';
import { useTranslator } from '@/lib/i18n';

/**
 * A sheet's content, as the registry draws it, with its close button named in the panel's language, where the
 * registry's says "Close" in English.
 */
export function SheetContent({
    children,
    showCloseButton = true,
    ...props
}: ComponentProps<typeof RegistrySheetContent>) {
    const t = useTranslator();
    return (
        <RegistrySheetContent data-halogen-sheet="" showCloseButton={false} {...props}>
            {children}
            {showCloseButton && (
                <SheetClose
                    render={<Button variant="ghost" size="icon-sm" className="absolute end-3 top-3" />}
                    aria-label={t('layout.close')}
                >
                    <XIcon aria-hidden="true" />
                </SheetClose>
            )}
        </RegistrySheetContent>
    );
}
