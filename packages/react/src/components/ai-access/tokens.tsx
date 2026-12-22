import {
    afterVisits,
    colorClass,
    fieldErrors,
    isConfirmationRequired,
    requestJson,
    type AccessTokenItem,
    type AiAccessState,
    type CreatedAccessToken,
    type NewAccessTokenOptions,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { CopyIcon, KeyRoundIcon } from 'lucide-react';
import { useEffect, useId, useState } from 'react';
import { grantText, scopeText, VISIT } from '@/components/ai-access/grants';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { CredentialRow, useDay } from '@/components/credential-row';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { RequiredMark } from '@/components/fields/field-label';
import { Narrowing, RadioChoice, toggled } from '@/components/narrowing';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { RadioGroup } from '@/components/ui/radio-group';
import { body } from '@/lib/body';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// The confirm page returns to the profile with it, which opens New token again.
const RESUME = 'new_token';

export function Tokens({ state, url: tokensUrl }: { state: AiAccessState; url: string }) {
    const t = useTranslator();
    const day = useDay();
    const { url } = usePage();
    const [creating, setCreating] = useState(false);
    const [revoking, setRevoking] = useState<AccessTokenItem | null>(null);
    // Back from the confirm page that New token asked for, the modal opens again, and the URL drops the query in place,
    // so that a reload or a step through the history doesn't open it once more. The URL changes once the visit that
    // brought the page has finished.
    useEffect(() => {
        const current = new URL(url, window.location.origin);
        if (!state.newToken || !current.searchParams.has(RESUME)) return;
        setCreating(true);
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
    }, [url, state.newToken]);

    return (
        // A field set grows to its longest word, or to a name on one line, unless it is told not to.
        <FieldSet className="min-w-0">
            <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="flex min-w-0 flex-[1_1_12rem] flex-col gap-1">
                    <FieldLegend variant="label" className="mb-0">
                        {t('ai.tokens.title')}
                    </FieldLegend>
                    <FieldDescription>{t('ai.tokens.description')}</FieldDescription>
                </div>
                {state.newToken && (
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => setCreating(true)}
                    >
                        {t('ai.tokens.new')}
                    </Button>
                )}
            </div>
            {state.tokens.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t('ai.tokens.empty')}</p>
            ) : (
                <ul className="flex flex-col gap-2">
                    {state.tokens.map((token) => (
                        <CredentialRow
                            key={token.id}
                            icon={<KeyRoundIcon className="size-4" />}
                            title={token.name}
                            badge={token.isExpired ? t('ai.tokens.expired') : undefined}
                            lines={[
                                grantText(t, token.grant),
                                [
                                    t('ai.created_at', { date: day(token.createdAt) }),
                                    token.lastUsedAt
                                        ? t('ai.last_used_at', { date: day(token.lastUsedAt) })
                                        : t('ai.never_used'),
                                    token.isExpired ? null : t('ai.tokens.expires_at', { date: day(token.expiresAt) }),
                                ]
                                    .filter(Boolean)
                                    .join(' · '),
                            ]}
                            action={t('ai.revoke')}
                            onAction={() => setRevoking(token)}
                        />
                    ))}
                </ul>
            )}
            {state.newToken && (
                <ResponsiveDialog open={creating} onOpenChange={setCreating} container={body}>
                    <ResponsiveDialogContent>
                        {creating && (
                            <NewToken url={tokensUrl} options={state.newToken} onDone={() => setCreating(false)} />
                        )}
                    </ResponsiveDialogContent>
                </ResponsiveDialog>
            )}
            <ConfirmDialog
                open={!!revoking}
                onClose={() => setRevoking(null)}
                title={t('ai.tokens.revoke_title')}
                description={t('ai.tokens.revoke_description', { name: revoking?.name ?? '' })}
                submit={t('ai.revoke')}
                danger
                onConfirm={() => revoking && router.delete(`${tokensUrl}/${encodeURIComponent(revoking.id)}`, VISIT)}
            />
        </FieldSet>
    );
}

// The answer alone holds the token, which the modal shows once. A user who hasn't confirmed it's them recently goes to
// the confirm page, which returns here with the modal open again.
function NewToken({ url, options, onDone }: { url: string; options: NewAccessTokenOptions; onDone: () => void }) {
    const t = useTranslator();
    const id = useId();
    const [name, setName] = useState('');
    const [scopes, setScopes] = useState<string[]>(options.scopes.includes('read') ? ['read'] : []);
    // The slugs and the keys that the user picks, or `null` for all of them.
    const [resources, setResources] = useState<string[] | null>(null);
    const [tenants, setTenants] = useState<string[] | null>(null);
    const [days, setDays] = useState(String(options.defaultExpiresInDays));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [pending, setPending] = useState(false);
    const [created, setCreated] = useState<CreatedAccessToken | null>(null);

    if (created) return <CreatedToken created={created} onDone={onDone} />;

    const submit = async () => {
        if (resources?.length === 0 || tenants?.length === 0) {
            setErrors({
                ...(resources?.length === 0 && { resources: t('ai.tokens.resources_required') }),
                ...(tenants?.length === 0 && { tenants: t('ai.tokens.tenants_required') }),
            });
            return;
        }
        setPending(true);
        setErrors({});
        await afterVisits();
        try {
            setCreated(
                await requestJson<CreatedAccessToken>({
                    method: 'post',
                    url,
                    data: {
                        name,
                        scopes,
                        resources: resources ?? [],
                        tenants: tenants ?? [],
                        expiresInDays: Number(days),
                    },
                }),
            );
            // The list shows the new token behind the modal, which keeps its plain text out of the page's props.
            router.reload({ only: ['aiAccess'] });
        } catch (failure) {
            if (isConfirmationRequired(failure)) {
                router.visit(options.confirmUrl);
                return;
            }
            const invalid = fieldErrors(failure);
            if (invalid) {
                setErrors(invalid);
            } else {
                void toast({ status: 'danger', title: t('ai.tokens.failed') });
            }
        } finally {
            setPending(false);
        }
    };

    return (
        <>
            <DialogHeader>
                <DialogTitle>{t('ai.tokens.new')}</DialogTitle>
                <DialogDescription>{t('ai.tokens.new_description')}</DialogDescription>
            </DialogHeader>
            <form
                noValidate
                onSubmit={(event) => {
                    // React carries the submit through its own tree to the page's form, which holds this one only there.
                    event.preventDefault();
                    event.stopPropagation();
                    void submit();
                }}
            >
                <FieldGroup>
                    <Field data-invalid={!!errors.name}>
                        <span className="flex items-baseline">
                            <FieldLabel htmlFor={`${id}-name`}>{t('ai.tokens.name')}</FieldLabel>
                            <RequiredMark />
                        </span>
                        <Input
                            id={`${id}-name`}
                            value={name}
                            onChange={(event) => setName(event.target.value)}
                            maxLength={255}
                            required
                            autoFocus
                            aria-invalid={!!errors.name}
                            aria-describedby={`${id}-name-hint`}
                            className={fieldSurface}
                        />
                        <FieldDescription id={`${id}-name-hint`}>{t('ai.tokens.name_hint')}</FieldDescription>
                        <FieldError>{errors.name}</FieldError>
                    </Field>
                    <FieldSet data-invalid={!!errors.scopes}>
                        <FieldLegend variant="label">{t('ai.tokens.scopes')}</FieldLegend>
                        {options.scopes.map((scope) => (
                            <Field key={scope} orientation="horizontal">
                                <Checkbox
                                    id={`${id}-scope-${scope}`}
                                    checked={scopes.includes(scope)}
                                    onCheckedChange={(on) => setScopes(toggled(scopes, scope, on === true))}
                                    aria-describedby={`${id}-scope-${scope}-description`}
                                />
                                <FieldContent>
                                    <FieldLabel htmlFor={`${id}-scope-${scope}`} className="font-normal">
                                        {scopeText(t, scope)}
                                    </FieldLabel>
                                    <FieldDescription id={`${id}-scope-${scope}-description`}>
                                        {scopeText(t, scope, 1)}
                                    </FieldDescription>
                                </FieldContent>
                            </Field>
                        ))}
                        <FieldError>{errors.scopes}</FieldError>
                    </FieldSet>
                    <Narrowing
                        id={`${id}-resource`}
                        legend={t('ai.tokens.resources')}
                        all={t('ai.all_resources')}
                        some={t('ai.tokens.chosen_resources')}
                        options={options.resources}
                        chosen={resources}
                        onChosen={setResources}
                        error={errors.resources}
                    />
                    {!!options.tenants?.length && (
                        <Narrowing
                            id={`${id}-tenant`}
                            legend={t('ai.tokens.tenants')}
                            all={t('ai.tokens.all_tenants')}
                            some={t('ai.tokens.chosen_tenants')}
                            options={options.tenants}
                            chosen={tenants}
                            onChosen={setTenants}
                            error={errors.tenants}
                        />
                    )}
                    <FieldSet data-invalid={!!errors.expiresInDays}>
                        <FieldLegend variant="label" id={`${id}-expiry`}>
                            {t('ai.tokens.expiry')}
                        </FieldLegend>
                        <RadioGroup
                            value={days}
                            onValueChange={(value) => setDays(String(value))}
                            aria-labelledby={`${id}-expiry`}
                            className="flex flex-wrap gap-x-6 gap-y-3"
                        >
                            {options.expiresInDays.map((count) => (
                                <RadioChoice
                                    key={count}
                                    id={`${id}-days-${count}`}
                                    value={String(count)}
                                    label={t('ai.tokens.days', { count })}
                                />
                            ))}
                        </RadioGroup>
                        <FieldError>{errors.expiresInDays}</FieldError>
                    </FieldSet>
                    <DialogFooter>
                        <DialogClose
                            render={
                                <Button
                                    type="button"
                                    variant="outline"
                                    className={cn('h-control', controlSurface)}
                                    disabled={pending}
                                />
                            }
                        >
                            {t('actions.cancel')}
                        </DialogClose>
                        <SubmitButton pending={pending}>{t('ai.tokens.create')}</SubmitButton>
                    </DialogFooter>
                </FieldGroup>
            </form>
        </>
    );
}

// Shown once, with the panel's MCP URL that a client connects to, which a panel that serves its HTTP API alone has none of.
function CreatedToken({ created, onDone }: { created: CreatedAccessToken; onDone: () => void }) {
    const t = useTranslator();
    const id = useId();
    const copyable = (field: string, label: string, value: string) => (
        <Field>
            <FieldLabel htmlFor={`${id}-${field}`}>{label}</FieldLabel>
            <div className="flex gap-2">
                <Input id={`${id}-${field}`} value={value} readOnly className={cn('font-mono', fieldSurface)} />
                <Button
                    variant="outline"
                    size="icon"
                    className={cn('size-control', controlSurface)}
                    aria-label={`${t('ai.copy')} ${label}`}
                    onClick={() => void copyText(value, t)}
                >
                    <CopyIcon aria-hidden />
                </Button>
            </div>
        </Field>
    );
    return (
        <>
            <DialogHeader>
                <DialogTitle>{t('ai.tokens.created')}</DialogTitle>
                <DialogDescription>{t('ai.tokens.copy_once')}</DialogDescription>
            </DialogHeader>
            <FieldGroup>
                {copyable('token', t('ai.tokens.token'), created.plainText)}
                {created.mcpUrl !== undefined && copyable('mcp', t('ai.mcp_url'), created.mcpUrl)}
            </FieldGroup>
            <DialogFooter>
                <Button className={cn('h-control', colorClass('primary', 'solid'))} onClick={onDone}>
                    {t('ai.tokens.done')}
                </Button>
            </DialogFooter>
        </>
    );
}
