import { isBlankText, type RegisteredPasskey } from '@halogenhq/core';
import { createPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { router } from '@inertiajs/react';
import { KeyRoundIcon } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { CredentialRow, useDay } from '@/components/credential-row';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { Factor, useSetUp, VISIT } from '@/components/multi-factor/factor';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export function Passkeys({
    base,
    passkeys,
    confirmUrl,
}: {
    base: string;
    passkeys: RegisteredPasskey[];
    confirmUrl: string;
}) {
    const t = useTranslator();
    const day = useDay();
    const [adding, setAdding] = useState(false);
    const [removing, setRemoving] = useState<RegisteredPasskey | null>(null);

    return (
        <Factor
            icon={<KeyRoundIcon className="size-4" />}
            title={t('auth.multi_factor.passkey.label')}
            description={t('auth.multi_factor.passkey.description')}
            isEnabled={passkeys.length > 0}
            details={
                passkeys.length > 0 && (
                    <ul className="mt-2 flex flex-col gap-2">
                        {passkeys.map((passkey) => (
                            <CredentialRow
                                key={passkey.id}
                                title={passkey.name}
                                lines={[
                                    [
                                        t('auth.multi_factor.passkey.added_on', { date: day(passkey.createdAt) }),
                                        passkey.lastUsedAt &&
                                            t('auth.multi_factor.passkey.last_used', { date: day(passkey.lastUsedAt) }),
                                    ]
                                        .filter(Boolean)
                                        .join(' · '),
                                ]}
                                action={t('auth.multi_factor.passkey.remove')}
                                onAction={() => setRemoving(passkey)}
                            />
                        ))}
                    </ul>
                )
            }
        >
            <Button variant="outline" className={cn('h-control', controlSurface)} onClick={() => setAdding(true)}>
                {t('auth.multi_factor.passkey.add')}
            </Button>
            <ResponsiveDialog open={adding} onOpenChange={setAdding}>
                <ResponsiveDialogContent>
                    {adding && <AddPasskey base={base} confirmUrl={confirmUrl} onDone={() => setAdding(false)} />}
                </ResponsiveDialogContent>
            </ResponsiveDialog>
            <ConfirmDialog
                open={!!removing}
                onClose={() => setRemoving(null)}
                title={t('auth.multi_factor.passkey.remove_heading', { name: removing?.name ?? '' })}
                description={t('auth.multi_factor.passkey.remove_description')}
                submit={t('auth.multi_factor.passkey.remove')}
                danger
                onConfirm={() =>
                    removing && router.delete(`${base}/passkeys/${encodeURIComponent(removing.id)}`, VISIT)
                }
            />
        </Factor>
    );
}

// Registers the credential that the browser's ceremony answers. An answer ends its ceremony, so a refused one starts
// another.
function AddPasskey({ base, confirmUrl, onDone }: { base: string; confirmUrl: string; onDone: () => void }) {
    const t = useTranslator();
    const [name, setName] = useState('');
    const [pending, setPending] = useState(false);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const supported = isPasskeySupported();
    const {
        data: options,
        failed,
        reload,
    } = useSetUp<Parameters<typeof createPasskey>[0]>(supported ? `${base}/passkeys/create` : null, confirmUrl);

    const add = async () => {
        if (!options) return;
        setErrors({});
        setPending(true);
        const credential = await createPasskey(options).catch(() => null);
        if (!credential) {
            setErrors({ credential: t('auth.multi_factor.passkey.failed') });
            setPending(false);
            return;
        }
        router.post(
            `${base}/passkeys`,
            { name, credential },
            {
                ...VISIT,
                onSuccess: onDone,
                onError: (invalid) => {
                    setErrors(invalid);
                    reload();
                },
                onFinish: () => setPending(false),
            },
        );
    };

    return (
        <>
            <DialogHeader>
                <DialogTitle>{t('auth.multi_factor.passkey.add')}</DialogTitle>
                <DialogDescription>
                    {t(supported ? 'auth.multi_factor.passkey.description' : 'auth.multi_factor.passkey.unsupported')}
                </DialogDescription>
            </DialogHeader>
            {supported && (
                <form
                    noValidate
                    onSubmit={(event) => {
                        event.preventDefault();
                        void add();
                    }}
                >
                    <FieldGroup>
                        <Field data-invalid={!!(errors.name ?? errors.credential)}>
                            <FieldLabel htmlFor="mfa-passkey-name">{t('auth.multi_factor.passkey.name')}</FieldLabel>
                            <Input
                                id="mfa-passkey-name"
                                name="name"
                                value={name}
                                onChange={(event) => setName(event.target.value)}
                                maxLength={255}
                                required
                                autoFocus
                                aria-invalid={!!errors.name}
                                className={fieldSurface}
                            />
                            <FieldError>{errors.name ?? errors.credential}</FieldError>
                        </Field>
                        {failed && (
                            <p role="alert" className="text-sm text-destructive">
                                {t('auth.multi_factor.passkey.load_failed')}
                            </p>
                        )}
                        <SubmitButton pending={pending} disabled={!options || isBlankText(name)} className="w-full">
                            {t('auth.multi_factor.passkey.add')}
                        </SubmitButton>
                    </FieldGroup>
                </form>
            )}
        </>
    );
}
