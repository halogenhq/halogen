import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { Button } from '@/components/patterns/button';
import { SheetClose, SheetContent as RegistrySheetContent } from '@/components/ui/sheet';
import { useTranslator } from '@/lib/i18n';

// The registry's close button says "Close" in English, so this one takes the panel's language.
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
                    render={<Button variant="ghost" iconOnly size="sm" className="absolute end-3 top-3" />}
                    aria-label={t('layout.close')}
                >
                    <XIcon aria-hidden="true" />
                </SheetClose>
            )}
        </RegistrySheetContent>
    );
}
