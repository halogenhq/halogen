import type { EmailAuthenticationState } from '@halogenhq/core';
import { Form, router } from '@inertiajs/react';
import { MailIcon } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { controlSurface } from '@/components/fields/control-state';
import { CodeField } from '@/components/multi-factor/code-fields';
import { Factor, VISIT } from '@/components/multi-factor/factor';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Turning them on takes a code mailed for it, which opening the dialog asks for.
export function EmailAuthentication({ base, email }: { base: string; email: EmailAuthenticationState }) {
    const t = useTranslator();
    const [dialog, setDialog] = useState<'enable' | 'disable' | null>(null);
    const close = () => setDialog(null);
    const send = () => router.post(`${base}/email/codes`, {}, VISIT);

    return (
        <Factor
            icon={<MailIcon className="size-4" />}
            title={t('auth.multi_factor.email.label')}
            description={t('auth.multi_factor.email.description')}
            isEnabled={email.isEnabled}
        >
            {email.isEnabled ? (
                <Button
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    onClick={() => setDialog('disable')}
                >
                    {t('auth.multi_factor.disable')}
                </Button>
            ) : (
                <Button
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    onClick={() => {
                        setDialog('enable');
                        send();
                    }}
                >
                    {t('auth.multi_factor.enable')}
                </Button>
            )}
            <ResponsiveDialog open={dialog === 'enable'} onOpenChange={(open) => !open && close()}>
                <ResponsiveDialogContent>
                    <DialogHeader>
                        <DialogTitle>{t('auth.multi_factor.email.label')}</DialogTitle>
                        <DialogDescription>{t('auth.multi_factor.email.enter_code')}</DialogDescription>
                    </DialogHeader>
                    <Form action={`${base}/email`} method="post" options={VISIT} onSuccess={close} resetOnError>
                        {({ errors, processing }) => (
                            <FieldGroup>
                                <CodeField length={email.codeLength} error={errors.code} disabled={processing} />
                                <SubmitButton pending={processing} className="w-full">
                                    {t('auth.multi_factor.enable')}
                                </SubmitButton>
                                <Button variant="link" className="link-underline" onClick={send}>
                                    {t('auth.multi_factor.challenge.resend')}
                                </Button>
                            </FieldGroup>
                        )}
                    </Form>
                </ResponsiveDialogContent>
            </ResponsiveDialog>
            <ConfirmDialog
                open={dialog === 'disable'}
                onClose={close}
                title={t('auth.multi_factor.email.disable_heading')}
                description={t('auth.multi_factor.email.disable_description')}
                submit={t('auth.multi_factor.disable')}
                danger
                onConfirm={() => router.delete(`${base}/email`, VISIT)}
            />
        </Factor>
    );
}
