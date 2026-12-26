import type { PasswordConfirmation } from '@halogenhq/core';
import {
    acceptConfirmation,
    chooseConfirmation,
    confirmationDescription,
    dismissConfirmation,
    refuseConfirmation,
    resendConfirmationCode,
} from '@halogenhq/core/password-confirmation';
import { useHttp } from '@inertiajs/react';
import { useState } from 'react';
import { AuthLinkButton } from '@/components/auth-link';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge';
import { PasswordConfirmationForm } from '@/components/password-confirmation-form';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Asked = { confirmation: PasswordConfirmation; panelPath: string; loading: boolean };

// Over the page whose action asks for it, with what the confirm page offers.
export function PasswordConfirmationDialog({ open, ...asked }: Asked & { open: boolean }) {
    return (
        <ResponsiveDialog open={open} onOpenChange={(next) => !next && dismissConfirmation()}>
            <ResponsiveDialogContent className="gap-5 sm:max-w-sm! [&_[data-slot=field-separator-content]]:bg-popover">
                <Asking {...asked} />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

// Each time the dialog opens it starts over.
function Asking({ confirmation, panelPath, loading }: Asked) {
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    const { errors, processing, transform, post, clearErrors } = useHttp<ChallengeAnswer>({});
    const description = recovery ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(confirmation);
    const send = (answer: ChallengeAnswer, onError: () => void) => {
        transform(() => answer);
        post(confirmation.url, {
            onSuccess: acceptConfirmation,
            onError: () => {
                onError();
                if (answer.provider && confirmation.passkeyOptions) void chooseConfirmation(answer.provider, toast);
            },
        }).catch((failure: unknown) => refuseConfirmation(failure, toast));
    };

    return (
        <>
            <DialogHeader className="pe-8">
                <DialogTitle>{t('auth.password_confirmation.title')}</DialogTitle>
                {description && <DialogDescription>{t(description)}</DialogDescription>}
            </DialogHeader>
            <PasswordConfirmationForm
                confirmation={confirmation}
                panelPath={panelPath}
                form={{ errors, processing: processing || loading, send }}
                recovery={recovery}
                onRecovery={setRecovery}
                onResend={() => void resendConfirmationCode(toast)}
                onChoose={(provider) => {
                    clearErrors();
                    void chooseConfirmation(provider, toast);
                }}
            />
            <AuthLinkButton onClick={dismissConfirmation}>{t('actions.cancel')}</AuthLinkButton>
        </>
    );
}
