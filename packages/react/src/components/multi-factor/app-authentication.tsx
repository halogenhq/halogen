import type { AppAuthenticationSecret, AppAuthenticationState } from '@halogenhq/core';
import { qrCode } from '@halogenhq/core/multi-factor-authentication';
import { Form, router } from '@inertiajs/react';
import { CopyIcon, SmartphoneIcon, TriangleAlertIcon } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { CodeField } from '@/components/multi-factor/code-fields';
import { Factor, useSetUp, VISIT } from '@/components/multi-factor/factor';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Spinner } from '@/components/patterns/spinner';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The count from which the user is told to make new ones.
const LOW_RECOVERY_CODES = 3;

export function AppAuthentication({
    base,
    app,
    confirmUrl,
}: {
    base: string;
    app: AppAuthenticationState;
    confirmUrl: string;
}) {
    const t = useTranslator();
    const [dialog, setDialog] = useState<'set-up' | 'regenerate' | 'disable' | null>(null);
    const close = () => setDialog(null);

    return (
        <Factor
            icon={<SmartphoneIcon className="size-4" />}
            title={t('auth.multi_factor.app.label')}
            description={t('auth.multi_factor.app.description')}
            isEnabled={app.isEnabled}
            details={
                app.isEnabled &&
                app.isRecoverable && (
                    <RecoveryCodesRemaining
                        count={app.recoveryCodesRemaining}
                        canRegenerate={app.canRegenerateRecoveryCodes}
                    />
                )
            }
        >
            {app.isEnabled ? (
                <>
                    {app.isRecoverable && app.canRegenerateRecoveryCodes && (
                        <Button
                            variant="outline"
                            className={cn('h-control', controlSurface)}
                            onClick={() => setDialog('regenerate')}
                        >
                            {t('auth.multi_factor.recovery_codes.regenerate')}
                        </Button>
                    )}
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => setDialog('disable')}
                    >
                        {t('auth.multi_factor.disable')}
                    </Button>
                </>
            ) : (
                <Button
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    onClick={() => setDialog('set-up')}
                >
                    {t('auth.multi_factor.app.set_up')}
                </Button>
            )}
            <ResponsiveDialog open={dialog === 'set-up'} onOpenChange={(open) => !open && close()}>
                <ResponsiveDialogContent>
                    {dialog === 'set-up' && (
                        <AppSetUp base={base} length={app.codeLength} confirmUrl={confirmUrl} onDone={close} />
                    )}
                </ResponsiveDialogContent>
            </ResponsiveDialog>
            <ConfirmDialog
                open={dialog === 'regenerate'}
                onClose={close}
                title={t('auth.multi_factor.recovery_codes.regenerate')}
                description={t('auth.multi_factor.recovery_codes.regenerate_description')}
                submit={t('auth.multi_factor.recovery_codes.regenerate')}
                onConfirm={() => router.post(`${base}/app/recovery-codes`, {}, VISIT)}
            />
            <ConfirmDialog
                open={dialog === 'disable'}
                onClose={close}
                title={t('auth.multi_factor.app.disable_heading')}
                description={t('auth.multi_factor.app.disable_description')}
                submit={t('auth.multi_factor.disable')}
                danger
                onConfirm={() => router.delete(`${base}/app`, VISIT)}
            />
        </Factor>
    );
}

function RecoveryCodesRemaining({ count, canRegenerate }: { count: number; canRegenerate: boolean }) {
    const t = useTranslator();
    const remaining = t('auth.multi_factor.recovery_codes.remaining', { count });
    if (count > LOW_RECOVERY_CODES) return <p className="text-sm text-muted-foreground">{remaining}</p>;
    return (
        <p className="flex items-start gap-1.5 text-sm text-warning-text">
            <TriangleAlertIcon aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
            <span>
                {remaining}. {canRegenerate && t('auth.multi_factor.recovery_codes.running_low')}
            </span>
        </p>
    );
}

// The new secret never enters the page's props.
function AppSetUp({
    base,
    length,
    confirmUrl,
    onDone,
}: {
    base: string;
    length: number;
    confirmUrl: string;
    onDone: () => void;
}) {
    const t = useTranslator();
    const { data: secret, failed } = useSetUp<AppAuthenticationSecret>(`${base}/app/create`, confirmUrl);

    return (
        <>
            <DialogHeader>
                <DialogTitle>{t('auth.multi_factor.app.label')}</DialogTitle>
                <DialogDescription>{t('auth.multi_factor.app.set_up_description')}</DialogDescription>
            </DialogHeader>
            {failed ? (
                <p role="alert" className="text-sm text-destructive">
                    {t('auth.multi_factor.app.load_failed')}
                </p>
            ) : !secret ? (
                <div className="flex justify-center py-6" aria-busy>
                    <Spinner className="text-muted-foreground" />
                </div>
            ) : (
                <div className="flex flex-col items-center gap-4">
                    <QrCode text={secret.url} label={t('auth.multi_factor.app.qr_code')} />
                    <Field>
                        <FieldLabel htmlFor="mfa-app-secret">{t('auth.multi_factor.app.secret')}</FieldLabel>
                        <div className="flex gap-2">
                            <Input
                                id="mfa-app-secret"
                                value={secret.secret}
                                readOnly
                                className={cn('font-mono', fieldSurface)}
                            />
                            <Button
                                variant="outline"
                                size="icon"
                                className={cn('size-control', controlSurface)}
                                aria-label={t('auth.multi_factor.recovery_codes.copy')}
                                onClick={() => void copyText(secret.secret, t)}
                            >
                                <CopyIcon aria-hidden />
                            </Button>
                        </div>
                    </Field>
                    <Form
                        action={`${base}/app`}
                        method="post"
                        options={VISIT}
                        onSuccess={onDone}
                        resetOnError
                        className="w-full"
                    >
                        {({ errors, processing }) => (
                            <FieldGroup>
                                <CodeField length={length} error={errors.code} disabled={processing} />
                                <SubmitButton pending={processing} className="w-full">
                                    {t('auth.multi_factor.enable')}
                                </SubmitButton>
                            </FieldGroup>
                        )}
                    </Form>
                </div>
            )}
        </>
    );
}

// On a light ground that every camera reads.
function QrCode({ text, label }: { text: string; label: string }) {
    const { size, path } = qrCode(text);
    return (
        <svg
            role="img"
            aria-label={label}
            viewBox={`0 0 ${size} ${size}`}
            shapeRendering="crispEdges"
            className="size-48 rounded-md bg-white text-black"
        >
            <path d={path} fill="currentColor" />
        </svg>
    );
}
