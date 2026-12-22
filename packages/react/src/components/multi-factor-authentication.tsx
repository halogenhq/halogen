import {
    isBlankText,
    isConfirmationRequired,
    colorClass,
    type AppAuthenticationSecret,
    type MultiFactorAuthenticationProviderState,
    type AppAuthenticationState,
    type EmailAuthenticationState,
    type MultiFactorAuthenticationState,
    type OneTimeCodeInput,
    type RegisteredPasskey,
} from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { createPasskey, isPasskeySupported, qrCode } from '@halogenhq/core/multi-factor-authentication';
import { Form, resetLayoutProps, router, setLayoutProps } from '@inertiajs/react';
import {
    CopyIcon,
    KeyRoundIcon,
    LoaderCircleIcon,
    MailIcon,
    ShieldCheckIcon,
    SmartphoneIcon,
    TriangleAlertIcon,
} from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { sectionId } from '@/components/fields/section';
import { OneTimeCodeInputField } from '@/components/fields/one-time-code-input';
import { Icon } from '@/components/icon';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Section, type SectionVariant } from '@/components/patterns/section';
import { RecoveryCodesDialog } from '@/components/recovery-codes-dialog';
import { StatusBadge } from '@/components/patterns/status-badge';
import { SubmitButton } from '@/components/submit-button';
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
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';
import { usePanel } from '@/lib/panel-context';

// Under the panel's path.
const BASE = 'multi-factor-authentication';

// The count from which the user is told to make new ones.
const LOW_RECOVERY_CODES = 3;

// A wrong code leaves the dialog open, and the page's props then show the new state of each factor.
const VISIT = { preserveScroll: true, preserveState: true } as const;

// Every change leads a user who hasn't confirmed it's them recently to the confirm page first, which returns here. A code
// only proves that an app or a mailbox works, as it's turned on. The set-up page draws it `flat`, inside its own card.
export function MultiFactorAuthentication({
    state,
    variant,
    aside,
}: {
    state: MultiFactorAuthenticationState;
    variant?: SectionVariant;
    // Beside its heading, as the profile's sections are.
    aside?: boolean;
}) {
    const panel = usePanel();
    const t = useTranslator();
    const base = `${panel.path}/${BASE}`;

    return (
        <Section
            id={sectionId(t('auth.multi_factor.title'))}
            variant={variant}
            aside={aside}
            title={t('auth.multi_factor.title')}
            description={
                state.isRequired
                    ? `${t('auth.multi_factor.description')} ${t('auth.multi_factor.is_required')}`
                    : t('auth.multi_factor.description')
            }
        >
            <div className="flex flex-col divide-y">
                {state.app && <AppAuthentication base={base} app={state.app} confirmUrl={state.confirmUrl} />}
                {state.email && <EmailAuthentication base={base} email={state.email} />}
                {state.passkeys && <Passkeys base={base} passkeys={state.passkeys} confirmUrl={state.confirmUrl} />}
                {state.providers?.map((provider) => (
                    <HostedProvider key={provider.id} base={base} provider={provider} />
                ))}
            </div>
            <RecoveryCodesDialog />
        </Section>
    );
}

// The icon stays beside the name at every width, and the buttons go under the text on a phone.
function Factor(props: {
    icon: ReactNode;
    title: string;
    description?: string;
    isEnabled?: boolean;
    details?: ReactNode;
    children: ReactNode;
}) {
    const t = useTranslator();
    return (
        <div className="flex items-start gap-3 py-4 first:pt-0 last:pb-0">
            <span className="mt-0.5 text-muted-foreground" aria-hidden>
                {props.icon}
            </span>
            <div className="flex min-w-0 flex-1 flex-col gap-3 sm:flex-row sm:items-start">
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                    <div className="flex items-center gap-2">
                        <span className="text-sm font-medium">{props.title}</span>
                        {props.isEnabled !== undefined && (
                            <StatusBadge color={props.isEnabled ? 'success' : 'gray'}>
                                {t(props.isEnabled ? 'auth.multi_factor.on' : 'auth.multi_factor.off')}
                            </StatusBadge>
                        )}
                    </div>
                    {props.description && <p className="text-sm text-muted-foreground">{props.description}</p>}
                    {props.details}
                </div>
                <div className="flex flex-wrap gap-2">{props.children}</div>
            </div>
        </div>
    );
}

// Of the host's or a plugin's own, such as codes by text message. The server offers the user its actions, such as
// setting it up.
function HostedProvider({ base, provider }: { base: string; provider: MultiFactorAuthenticationProviderState }) {
    const url = `${base}/${encodeURIComponent(provider.id)}`;
    const runner = useActionRunner({ slug: provider.id, resourceUrl: url });
    const triggers = useRef<Record<string, HTMLButtonElement | null>>({});
    return (
        <Factor icon={<ShieldCheckIcon className="size-4" />} title={provider.label} isEnabled={provider.isEnabled}>
            {(provider.actions ?? []).map((action) => {
                const endpoint = `${url}/actions/${encodeURIComponent(action.name)}`;
                return (
                    <Button
                        key={action.name}
                        ref={(element) => {
                            triggers.current[action.name] = element;
                        }}
                        type="button"
                        size="sm"
                        variant={action.color === 'danger' ? 'destructive' : 'outline'}
                        className={cn('h-control-sm', action.color !== 'danger' && controlSurface)}
                        disabled={runner.running === endpoint}
                        onClick={() => runner.run(action, endpoint, triggers.current[action.name] ?? null)}
                    >
                        {action.icon && <Icon name={action.icon} />}
                        {action.label}
                    </Button>
                );
            })}
            {runner.modal}
        </Factor>
    );
}

// What a dialog asks for as it opens. A user who hasn't confirmed it's them recently goes to the confirm page before they
// enter anything.
function useSetUp<T>(url: string | null, confirmUrl: string) {
    const { data, error, reload } = useJson<T>(url);
    const confirms = isConfirmationRequired(error);
    useEffect(() => {
        if (confirms) router.visit(confirmUrl);
    }, [confirms, confirmUrl]);
    return { data, failed: error !== undefined && !confirms, reload };
}

function AppAuthentication({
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
                    <LoaderCircleIcon className="animate-spin text-muted-foreground" />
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

// Turning them on takes a code mailed for it, which opening the dialog asks for.
function EmailAuthentication({ base, email }: { base: string; email: EmailAuthenticationState }) {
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

function Passkeys({ base, passkeys, confirmUrl }: { base: string; passkeys: RegisteredPasskey[]; confirmUrl: string }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const [adding, setAdding] = useState(false);
    const [removing, setRemoving] = useState<RegisteredPasskey | null>(null);
    const date = (text: string) => formatDate(text, { format: 'date', locale, timeZone })?.text ?? text;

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
                            <li key={passkey.id} className="flex items-center gap-3 rounded-md border px-3 py-2">
                                <div className="flex min-w-0 flex-1 flex-col">
                                    <span className="truncate text-sm font-medium">{passkey.name}</span>
                                    <span className="text-xs text-muted-foreground">
                                        {t('auth.multi_factor.passkey.added_on', { date: date(passkey.createdAt) })}
                                        {passkey.lastUsedAt &&
                                            ` · ${t('auth.multi_factor.passkey.last_used', { date: date(passkey.lastUsedAt) })}`}
                                    </span>
                                </div>
                                <Button variant="ghost" size="sm" onClick={() => setRemoving(passkey)}>
                                    {t('auth.multi_factor.passkey.remove')}
                                </Button>
                            </li>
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

function ConfirmDialog(props: {
    open: boolean;
    onClose: () => void;
    title: string;
    description: string;
    submit: string;
    danger?: boolean;
    onConfirm: () => void;
}) {
    const t = useTranslator();
    return (
        <AlertDialog open={props.open} onOpenChange={(open) => !open && props.onClose()}>
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{props.title}</AlertDialogTitle>
                    <AlertDialogDescription>{props.description}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        className={cn('h-control', colorClass(props.danger ? 'danger' : 'primary', 'solid'))}
                        onClick={() => {
                            props.onConfirm();
                            props.onClose();
                        }}
                    >
                        {props.submit}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

// `code` in the form, which phones and password managers fill, and which submits the form once the last digit is in.
export function CodeField({ length, error, disabled }: { length: number; error?: string; disabled: boolean }) {
    const t = useTranslator();
    const [code, setCode] = useState('');
    const component: OneTimeCodeInput = {
        name: 'code',
        label: t('auth.multi_factor.code'),
        required: true,
        length,
        submitOnCompletion: true,
        autofocus: true,
    };
    return (
        <OneTimeCodeInputField
            component={component}
            value={code}
            onChange={(value) => setCode(value == null ? '' : String(value))}
            id="mfa-code"
            error={error}
            disabled={disabled}
        />
    );
}

// Whether a challenge takes a recovery code in place of the factor's code, and its switch. While it does, the page's
// description asks for one in place of the factor's instruction.
export function useRecoveryCode(): [boolean, (recovery: boolean) => void] {
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    useEffect(() => {
        if (!recovery) return;
        setLayoutProps({ description: t('auth.multi_factor.challenge.recovery') });
        return () => resetLayoutProps();
    }, [recovery, t]);
    return [recovery, setRecovery];
}

export function RecoveryCodeField({ error, disabled }: { error?: string; disabled: boolean }) {
    const t = useTranslator();
    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor="mfa-recovery-code">{t('auth.multi_factor.recovery_code')}</FieldLabel>
            <Input
                id="mfa-recovery-code"
                name="recovery_code"
                autoComplete="off"
                spellCheck={false}
                autoFocus
                required
                disabled={disabled}
                aria-invalid={!!error}
                className={cn('font-mono', fieldSurface)}
            />
            <FieldError>{error}</FieldError>
        </Field>
    );
}
