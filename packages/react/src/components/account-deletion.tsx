import { afterVisits, type AccountDeletionState } from '@halogenhq/core';
import { confirmFirst } from '@halogenhq/core/password-confirmation';
import { router, usePage } from '@inertiajs/react';
import { InfoIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { sectionId } from '@/components/fields/section';
import { Section } from '@/components/patterns/section';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// The confirm page returns to the profile with it, which opens the dialog again.
const RESUME = 'delete_account';

// A denied user sees the reason in place of the button.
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
        <Section id={sectionId(t('auth.account_deletion.title'))} aside title={t('auth.account_deletion.title')}>
            {state.denial ? (
                <p role="note" className="flex items-start gap-2 text-muted-foreground">
                    <InfoIcon aria-hidden className="mt-0.5 size-4 shrink-0" />
                    {state.denial}
                </p>
            ) : (
                <div className="flex gap-2">
                    <Button variant="destructive" onClick={() => setConfirming(true)}>
                        {t('auth.account_deletion.action')}
                    </Button>
                </div>
            )}
            <ConfirmDialog
                open={confirming}
                onClose={() => setConfirming(false)}
                title={t('auth.account_deletion.confirm.title')}
                description={t('auth.account_deletion.confirm.description')}
                submit={t('auth.account_deletion.action')}
                danger
                onConfirm={() =>
                    confirmFirst({ requiresPasswordConfirmation: true }, () =>
                        router.delete(state.url, { preserveScroll: true }),
                    )
                }
            />
        </Section>
    );
}
