import { confirmationDescription, type AskedConfirmation } from '@halogenhq/core/password-confirmation';
import { useHttp } from '@inertiajs/react';
import { useState } from 'react';
import type { ChallengeAnswer } from '@/components/multi-factor/challenge';
import { PasswordConfirmationForm } from '@/components/password-confirmation-form';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Props = { question: AskedConfirmation };

// Over the page whose action asks for it, with what the confirm page offers.
export function PasswordConfirmationDialog({ question }: Props) {
    return (
        <ResponsiveDialog open={question.open} onOpenChange={(next) => !next && question.dismiss()}>
            <ResponsiveDialogContent className="sm:max-w-sm!">
                <Asking key={question.id} question={question} />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

// Each question starts over.
function Asking({ question }: Props) {
    const { confirmation, panelPath, loading } = question;
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    const { errors, processing, transform, post, clearErrors } = useHttp<ChallengeAnswer>({});
    const description = recovery ? 'auth.multi_factor.challenge.recovery' : confirmationDescription(confirmation);
    const send = (answer: ChallengeAnswer, onError: () => void) => {
        transform(() => answer);
        post(confirmation.url, {
            onSuccess: (_, { status }) => question.accept(status, toast),
            onError: () => {
                onError();
                if (answer.provider && confirmation.passkeyOptions) void question.choose(answer.provider, toast);
            },
        }).catch((failure: unknown) => question.refuse(failure, toast));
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
                onResend={() => void question.resend(toast)}
                footer={(button) => (
                    <DialogFooter>
                        <Button type="button" variant="outline" onClick={question.dismiss}>
                            {t('actions.cancel')}
                        </Button>
                        {button}
                    </DialogFooter>
                )}
                onChoose={(provider) => {
                    clearErrors();
                    void question.choose(provider, toast);
                }}
            />
        </>
    );
}
