import type { PasswordConfirmation } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import type { ComponentProps } from 'react';
import { Challenge } from '@/components/multi-factor/challenge';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

type Props = Omit<ComponentProps<typeof Challenge>, 'challenge' | 'submit' | 'withPassword'> & {
    confirmation: PasswordConfirmation;
    panelPath: string;
};

// The confirm page's and the dialog's. A user with neither a password nor a second factor logs in again instead.
export function PasswordConfirmationForm({ confirmation, panelPath, ...challenge }: Props) {
    const t = useTranslator();
    const { hasPassword, providers } = confirmation;
    const { footer } = challenge;
    if (!hasPassword && providers.length === 0) {
        const button = (
            <Button
                className={footer ? undefined : 'w-full'}
                onClick={() => router.post(`${panelPath}/logout`, {}, { onSuccess: () => router.flushAll() })}
            >
                {t('auth.password_confirmation.log_in_again')}
            </Button>
        );
        return footer ? footer(button) : button;
    }
    return (
        <Challenge
            challenge={confirmation}
            submit={t('auth.password_confirmation.action')}
            withPassword={providers.length === 0}
            {...challenge}
        />
    );
}
