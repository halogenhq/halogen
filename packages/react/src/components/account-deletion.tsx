import { afterVisits, type AccountDeletionState } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { sectionId } from '@/components/fields/section';
import { Section } from '@/components/patterns/section';
import { Alert, AlertDescription } from '@/components/ui/alert';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The confirm page returns to the profile with it, which opens the dialog again.
const RESUME = 'delete_account';

// A user who hasn't confirmed it's them recently goes to the confirm page first. A denied user sees the reason in place
// of the button.
export function AccountDeletion({ state }: { state: AccountDeletionState }) {
    const t = useTranslator();
    const { url } = usePage();
    const [confirming, setConfirming] = useState(false);
    // Back from the confirm page, the dialog opens again, and the URL drops the query in place, so that a reload or a
    // step through the history doesn't open it once more. The URL changes once the visit that brought the page ends.
    useEffect(() => {
        const current = new URL(url, window.location.origin);
        if (state.denial || !current.searchParams.has(RESUME)) return;
        setConfirming(true);
        current.searchParams.delete(RESUME);
        let left = false;
        void afterVisits().then(() => {
            if (left) return;
            router.replace({
                url: current.pathname + current.search + current.hash,
                preserveScroll: true,
                preserveState: true,
            });
        });
        return () => {
            left = true;
        };
    }, [url, state.denial]);

    return (
        <Section
            id={sectionId(t('auth.account_deletion.title'))}
            aside
            title={t('auth.account_deletion.title')}
            description={t('auth.account_deletion.description')}
        >
            {state.denial ? (
                <Alert role="note">
                    <InfoIcon aria-hidden />
                    <AlertDescription>{state.denial}</AlertDescription>
                </Alert>
            ) : (
                <div className="flex gap-2">
                    <Button variant="destructive" className="h-control" onClick={() => setConfirming(true)}>
                        {t('auth.account_deletion.action')}
                    </Button>
                </div>
            )}
            <AlertDialog open={confirming} onOpenChange={setConfirming} container={body}>
                <AlertDialogContent data-halogen-modal="" className="modal">
                    <AlertDialogHeader>
                        <AlertDialogTitle>{t('auth.account_deletion.confirm.title')}</AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('auth.account_deletion.confirm.description')}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel className={cn('h-control', controlSurface)}>
                            {t('actions.cancel')}
                        </AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            className="h-control"
                            onClick={() => {
                                setConfirming(false);
                                void afterVisits().then(() => router.delete(state.url, { preserveScroll: true }));
                            }}
                        >
                            {t('auth.account_deletion.action')}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </Section>
    );
}
