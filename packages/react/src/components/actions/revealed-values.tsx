import { afterVisits, type RevealedValues as Revealed } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { CopyOnce } from '@/components/copy-once';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { useTranslator } from '@/lib/i18n';

// The values that an action's run reveals, over the page that the run comes back to once its modal has given the focus
// back. Neither clicking away nor a reload that carries no flash closes the dialog, since the server never shows them
// again.
export function RevealedValues() {
    const flashed = usePage().flash.revealedValues;
    const t = useTranslator();
    const [revealed, setRevealed] = useState<Revealed | null>(null);
    const [open, setOpen] = useState(false);
    useEffect(() => {
        if (!flashed) return;
        void afterVisits().then(() => {
            setRevealed(flashed);
            setOpen(true);
        });
    }, [flashed]);
    if (!revealed) return null;

    return (
        <ResponsiveDialog open={open} closeOnOutsidePress={false}>
            <ResponsiveDialogContent showCloseButton={false}>
                <CopyOnce
                    title={revealed.title}
                    description={revealed.description ?? t('actions.reveal.copy_once')}
                    values={revealed.values}
                    onDone={() => setOpen(false)}
                />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
