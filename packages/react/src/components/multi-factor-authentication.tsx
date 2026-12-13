import {
    colorClass,
    formatDate,
    type AppAuthenticationSecret,
    type MultiFactorAuthenticationProviderState,
    type AppAuthenticationState,
    type EmailAuthenticationState,
    type MultiFactorAuthenticationState,
    type OneTimeCodeInput,
    type RegisteredPasskey,
} from '@halogenhq/core';
import { Form, http, router, usePage } from '@inertiajs/react';
import { CopyIcon, KeyRoundIcon, LoaderCircleIcon, MailIcon, ShieldCheckIcon, SmartphoneIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { OneTimeCodeInputField } from '@/components/fields/one-time-code-input';
import { Icon } from '@/components/icon';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { RecoveryCodesDialog } from '@/components/recovery-codes-dialog';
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
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';
import { createPasskey, isPasskeySupported } from '@/lib/passkeys';
import { qrCode } from '@/lib/qr-code';
import { toast } from '@/lib/toast';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

/** Where the user's multi-factor authentication is managed, under the panel's path. */
const BASE = 'multi-factor-authentication';

/**
 * The visits of the section's forms: they keep the page's state, so that a wrong code leaves the dialog open, and the
 * page's props then show the new state of each factor.
 */
const VISIT = { preserveScroll: true, preserveState: true } as const;

/**
 * The user's second factors, on the profile and on the set-up page that a panel requiring one sends the user to: the
 * authenticator app with its recovery codes, codes by email and passkeys, each of those that the panel offers, with
 * whether it is on and the buttons that turn it on and off. Each change asks for proof of the factor: a code from the
 * app or the email, the passkey itself, or a recovery code. The recovery codes that turning the app on or replacing
 * them flashes show once, in a dialog.
 */
export function MultiFactorAuthentication({ state }: { state: MultiFactorAuthenticationState }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const base = `${panel.path}/${BASE}`;

    return (
        <section className="max-w-2xl rounded-lg border bg-card p-6">
            <FieldSet>
                <FieldLegend>{t('auth.multi_factor.title')}</FieldLegend>
                <FieldDescription>
                    {t('auth.multi_factor.description')}
                    {state.isRequired && ` ${t('auth.multi_factor.is_required')}`}
                </FieldDescription>
                <div className="flex flex-col divide-y">
                    {state.app && <AppAuthentication base={base} app={state.app} />}
                    {state.email && <EmailAuthentication base={base} email={state.email} />}
                    {state.passkeys && <Passkeys base={base} passkeys={state.passkeys} />}
                    {state.providers?.map((provider) => (
                        <HostedProvider key={provider.id} base={base} provider={provider} />
                    ))}
                </div>
            </FieldSet>
            <RecoveryCodesDialog />
        </section>
    );
}

/** A factor's row: its icon, name, description, whether it is on, and its buttons. */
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
        <div className="flex flex-col gap-3 py-4 first:pt-0 last:pb-0 sm:flex-row sm:items-start">
            <span className="mt-0.5 text-muted-foreground" aria-hidden>
                {props.icon}
            </span>
            <div className="flex min-w-0 flex-1 flex-col gap-1">
                <div className="flex items-center gap-2">
                    <span className="text-sm font-medium">{props.title}</span>
                    {props.isEnabled !== undefined && (
                        <Badge variant={props.isEnabled ? 'default' : 'outline'}>
                            {t(props.isEnabled ? 'auth.multi_factor.on' : 'auth.multi_factor.off')}
                        </Badge>
                    )}
                </div>
                {props.description && <p className="text-sm text-muted-foreground">{props.description}</p>}
                {props.details}
            </div>
            <div className="flex flex-wrap gap-2">{props.children}</div>
        </div>
    );
}

/**
 * A provider of the host's or a plugin's own, such as codes by text message: whether it is on, and the actions that
 * the server offers the user on it, such as setting it up or turning it off, each of which may open its modal.
 */
function HostedProvider({ base, provider }: { base: string; provider: MultiFactorAuthenticationProviderState }) {
    const url = `${base}/${encodeURIComponent(provider.id)}`;
    const runner = useActionRunner(provider.id, url);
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

/** The authenticator app: its set-up with a QR code, its recovery codes, and turning it off. */
function AppAuthentication({ base, app }: { base: string; app: AppAuthenticationState }) {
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
                    <p className="text-sm text-muted-foreground">
                        {t('auth.multi_factor.recovery_codes.remaining', { count: app.recoveryCodesRemaining })}
                    </p>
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
                <Button className={cn('h-control', colorClass('primary', 'solid'))} onClick={() => setDialog('set-up')}>
                    {t('auth.multi_factor.app.set_up')}
                </Button>
            )}
            <ResponsiveDialog open={dialog === 'set-up'} onOpenChange={(open) => !open && close()}>
                <ResponsiveDialogContent>
                    {dialog === 'set-up' && <AppSetUp base={base} length={app.codeLength} onDone={close} />}
                </ResponsiveDialogContent>
            </ResponsiveDialog>
            <ConfirmDialog
                open={dialog === 'regenerate'}
                onClose={close}
                title={t('auth.multi_factor.recovery_codes.regenerate')}
                description={t('auth.multi_factor.recovery_codes.regenerate_description')}
                action={`${base}/app/recovery-codes`}
                method="post"
                submit={t('auth.multi_factor.recovery_codes.regenerate')}
                length={app.codeLength}
                withRecoveryCode={app.isRecoverable}
            />
            <ConfirmDialog
                open={dialog === 'disable'}
                onClose={close}
                title={t('auth.multi_factor.disable')}
                description={t('auth.multi_factor.app.disable_description')}
                action={`${base}/app`}
                method="delete"
                submit={t('auth.multi_factor.disable')}
                length={app.codeLength}
                withRecoveryCode={app.isRecoverable}
            />
        </Factor>
    );
}

/**
 * The app's set-up: a new secret, which it asks for as it opens and which never enters the page's props, as a QR code
 * and as text, and the code that confirms it.
 */
function AppSetUp({ base, length, onDone }: { base: string; length: number; onDone: () => void }) {
    const t = useTranslator();
    const [secret, setSecret] = useState<AppAuthenticationSecret | null>(null);
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'get',
                url: `${base}/app/create`,
                headers: { Accept: 'application/json' },
                signal: controller.signal,
            })
            .then((response) => setSecret(JSON.parse(response.data) as AppAuthenticationSecret))
            .catch(() => {
                if (!controller.signal.aborted) setFailed(true);
            });
        return () => controller.abort();
    }, [base]);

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

/** The QR code of `text`, drawn in the page's colours on a light ground that every camera reads. */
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

/** Codes by email: turning them on or off takes a code mailed for it, which the dialog asks for as it opens. */
function EmailAuthentication({ base, email }: { base: string; email: EmailAuthenticationState }) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const send = () => router.post(`${base}/email/codes`, {}, VISIT);
    const title = t(email.isEnabled ? 'auth.multi_factor.disable' : 'auth.multi_factor.enable');

    return (
        <Factor
            icon={<MailIcon className="size-4" />}
            title={t('auth.multi_factor.email.label')}
            description={t('auth.multi_factor.email.description')}
            isEnabled={email.isEnabled}
        >
            <Button
                variant={email.isEnabled ? 'outline' : 'default'}
                className={cn('h-control', email.isEnabled ? controlSurface : colorClass('primary', 'solid'))}
                onClick={() => {
                    setOpen(true);
                    send();
                }}
            >
                {title}
            </Button>
            <ConfirmDialog
                open={open}
                onClose={() => setOpen(false)}
                title={t('auth.multi_factor.email.label')}
                description={t('auth.multi_factor.email.enter_code')}
                action={`${base}/email`}
                method={email.isEnabled ? 'delete' : 'post'}
                submit={title}
                length={email.codeLength}
                footer={
                    <Button variant="link" onClick={send}>
                        {t('auth.multi_factor.challenge.resend')}
                    </Button>
                }
            />
        </Factor>
    );
}

/** The user's passkeys, each with when it was added and last used, and the button that adds another. */
function Passkeys({ base, passkeys }: { base: string; passkeys: RegisteredPasskey[] }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const [adding, setAdding] = useState(false);
    const [removing, setRemoving] = useState<RegisteredPasskey | null>(null);
    const date = (text: string) => formatDate('date', text, { timeZone: panel.timezone })?.text ?? text;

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
            <Button
                variant={passkeys.length > 0 ? 'outline' : 'default'}
                className={cn('h-control', passkeys.length > 0 ? controlSurface : colorClass('primary', 'solid'))}
                onClick={() => setAdding(true)}
            >
                {t('auth.multi_factor.passkey.add')}
            </Button>
            <ResponsiveDialog open={adding} onOpenChange={setAdding}>
                <ResponsiveDialogContent>
                    {adding && <AddPasskey base={base} onDone={() => setAdding(false)} />}
                </ResponsiveDialogContent>
            </ResponsiveDialog>
            <AlertDialog open={!!removing} onOpenChange={(open) => !open && setRemoving(null)}>
                <AlertDialogContent data-halogen-modal="" className="modal">
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('auth.multi_factor.passkey.remove_heading', { name: removing?.name ?? '' })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('auth.multi_factor.passkey.remove_description')}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={() => {
                                if (removing)
                                    router.delete(`${base}/passkeys/${encodeURIComponent(removing.id)}`, VISIT);
                                setRemoving(null);
                            }}
                        >
                            {t('auth.multi_factor.passkey.remove')}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </Factor>
    );
}

/** A new passkey: its name, then the browser's ceremony with the server's options, whose credential it registers. */
function AddPasskey({ base, onDone }: { base: string; onDone: () => void }) {
    const t = useTranslator();
    const [name, setName] = useState('');
    const [pending, setPending] = useState(false);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const supported = isPasskeySupported();

    const add = async () => {
        setPending(true);
        try {
            const response = await http.getClient().request({
                method: 'get',
                url: `${base}/passkeys/create`,
                headers: { Accept: 'application/json' },
            });
            const credential = await createPasskey(JSON.parse(response.data) as Parameters<typeof createPasskey>[0]);
            if (!credential) {
                void toast({ status: 'danger', title: t('auth.multi_factor.passkey.failed') });
                setPending(false);
                return;
            }
            router.post(
                `${base}/passkeys`,
                { name, credential },
                {
                    ...VISIT,
                    onSuccess: onDone,
                    onError: setErrors,
                    onFinish: () => setPending(false),
                },
            );
        } catch {
            void toast({ status: 'danger', title: t('auth.multi_factor.passkey.failed') });
            setPending(false);
        }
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
                        <SubmitButton pending={pending} disabled={!name.trim()} className="w-full">
                            {t('auth.multi_factor.passkey.add')}
                        </SubmitButton>
                    </FieldGroup>
                </form>
            )}
        </>
    );
}

/**
 * A dialog that asks for a code, or a recovery code instead when `withRecoveryCode`, before it sends `method` to
 * `action`, and closes once the server takes it.
 */
function ConfirmDialog(props: {
    open: boolean;
    onClose: () => void;
    title: string;
    description: string;
    action: string;
    method: 'post' | 'delete';
    submit: string;
    length: number;
    withRecoveryCode?: boolean;
    footer?: ReactNode;
}) {
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);

    return (
        <ResponsiveDialog
            open={props.open}
            onOpenChange={(open) => !open && props.onClose()}
            onOpenChangeComplete={(open) => !open && setRecovery(false)}
        >
            <ResponsiveDialogContent>
                <DialogHeader>
                    <DialogTitle>{props.title}</DialogTitle>
                    <DialogDescription>{props.description}</DialogDescription>
                </DialogHeader>
                <Form
                    action={props.action}
                    method={props.method}
                    options={VISIT}
                    onSuccess={props.onClose}
                    resetOnError
                >
                    {({ errors, processing }) => (
                        <FieldGroup>
                            {recovery ? (
                                <RecoveryCodeField error={errors.recovery_code} disabled={processing} />
                            ) : (
                                <CodeField length={props.length} error={errors.code} disabled={processing} />
                            )}
                            <SubmitButton pending={processing} className="w-full">
                                {props.submit}
                            </SubmitButton>
                            {props.withRecoveryCode && (
                                <Button variant="link" onClick={() => setRecovery((shown) => !shown)}>
                                    {t(
                                        recovery
                                            ? 'auth.multi_factor.app.use_code'
                                            : 'auth.multi_factor.app.use_recovery_code',
                                    )}
                                </Button>
                            )}
                            {props.footer}
                        </FieldGroup>
                    )}
                </Form>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/**
 * A one-time code's digits, `code` in the form, which phones and password managers fill and which submits the form
 * once the last digit is in.
 */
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

/** One of the user's recovery codes, `recovery_code` in the form. */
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
