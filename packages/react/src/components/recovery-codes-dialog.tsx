import { colorClass } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { CopyIcon, DownloadIcon } from 'lucide-react';
import { useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/**
 * The recovery codes that turning the authenticator app on, or replacing them, flashes as `recoveryCodes`: they show
 * once, here, with buttons that copy them and download them as a text file, until the user says they saved them.
 * Clicking away doesn't close it, since the server never shows them again.
 */
export function RecoveryCodesDialog() {
    const codes = usePage().flash.recoveryCodes;
    const t = useTranslator();
    const [saved, setSaved] = useState<string[] | null>(null);
    if (!codes?.length) return null;
    const text = codes.join('\n');

    return (
        <ResponsiveDialog open={saved !== codes} closeOnOutsidePress={false}>
            <ResponsiveDialogContent showCloseButton={false}>
                <DialogHeader>
                    <DialogTitle>{t('auth.multi_factor.recovery_codes.title')}</DialogTitle>
                    <DialogDescription>{t('auth.multi_factor.recovery_codes.description')}</DialogDescription>
                </DialogHeader>
                <ul className="grid grid-cols-2 gap-2 rounded-md bg-muted p-4 font-mono text-sm">
                    {codes.map((code) => (
                        <li key={code}>{code}</li>
                    ))}
                </ul>
                <DialogFooter>
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => void copyText(text, t)}
                    >
                        <CopyIcon data-icon="inline-start" aria-hidden />
                        {t('auth.multi_factor.recovery_codes.copy')}
                    </Button>
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => download(text)}
                    >
                        <DownloadIcon data-icon="inline-start" aria-hidden />
                        {t('auth.multi_factor.recovery_codes.download')}
                    </Button>
                    <Button className={cn('h-control', colorClass('primary', 'solid'))} onClick={() => setSaved(codes)}>
                        {t('auth.multi_factor.recovery_codes.saved')}
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/** Downloads `text` as `recovery-codes.txt`. */
function download(text: string) {
    const url = URL.createObjectURL(new Blob([`${text}\n`], { type: 'text/plain' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'recovery-codes.txt';
    link.click();
    URL.revokeObjectURL(url);
}
