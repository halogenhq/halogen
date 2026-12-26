import { getConfirmation, subscribeToConfirmation } from '@halogenhq/core/password-confirmation';
import { useSyncExternalStore } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';
import { LocaleContext } from '@/lib/panel-context';

const PasswordConfirmationDialog = lazyExport(
    () => import('@/components/password-confirmation-dialog'),
    'PasswordConfirmationDialog',
);

// Beside the page, since any action of it may ask, over whatever is open.
export function PasswordConfirmationPrompt() {
    const asked = useSyncExternalStore(subscribeToConfirmation, getConfirmation, () => undefined);
    if (!asked) return null;
    const { locale, ...dialog } = asked;
    return (
        <LocaleContext value={locale}>
            <Suspense>
                <PasswordConfirmationDialog {...dialog} />
            </Suspense>
        </LocaleContext>
    );
}
