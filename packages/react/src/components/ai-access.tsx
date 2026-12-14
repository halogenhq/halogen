import {
    afterRequests,
    colorClass,
    formatDate,
    type AccessTokenItem,
    type AiAccessState,
    type AiClientItem,
    type AiGrantSummary,
    type CreatedAccessToken,
    type MessageKey,
    type NewAccessTokenOptions,
    type Translator,
} from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { BotIcon, CopyIcon, KeyRoundIcon } from 'lucide-react';
import { useEffect, useId, useState, type ReactNode } from 'react';
import { RequiredMark } from '@/components/fields/field-label';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Section } from '@/components/patterns/section';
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
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

/** The visits that revoke: they keep the page's scroll and state, and the page's props then show the list without it. */
const VISIT = { preserveScroll: true, preserveState: true } as const;

/** The query that the confirm page returns to the profile with, which opens New token again. */
const RESUME = 'new_token';

/** Each scope's label and what it lets a client do, by its wire name. */
const SCOPES = {
    read: ['ai.scopes.read', 'ai.scopes.read_description'],
    write: ['ai.scopes.write', 'ai.scopes.write_description'],
    delete: ['ai.scopes.delete', 'ai.scopes.delete_description'],
    actions: ['ai.scopes.actions', 'ai.scopes.actions_description'],
} as const satisfies Record<string, readonly [MessageKey, MessageKey]>;

/** The label of `scope`, or its wire name for a scope that this renderer doesn't know yet. */
function scopeText(t: Translator, scope: string, part: 0 | 1 = 0) {
    return scope in SCOPES ? t(SCOPES[scope as keyof typeof SCOPES][part]) : scope;
}

/**
 * The `AiAccess` component of a page's form: the user's AI access that the page sends as its `aiAccess` prop, or
 * nothing on a page that sends none, as in a panel that keeps no personal access tokens and has no OAuth server.
 */
export function AiAccessContent() {
    const { aiAccess } = usePage<{ aiAccess?: AiAccessState | null }>().props;
    return aiAccess ? <AiAccess state={aiAccess} /> : null;
}

/**
 * A user's AI access: their personal access tokens, in a panel that keeps them, and the AI clients connected to them,
 * in a panel with an OAuth server, each with what it may do and Revoke. On the user's own page, New token creates a
 * token, after a recent confirmation, and shows it once with the panel's MCP URL; on another user's View page, an
 * admin sees and revokes them.
 */
export function AiAccess({ state }: { state: AiAccessState }) {
    const t = useTranslator();
    const id = useId();
    const own = state.isOwn;
    // A region named by its title, which a page reaches among its others.
    return (
        <div role="region" aria-labelledby={id}>
            <Section
                title={<span id={id}>{t('ai.title')}</span>}
                description={t(own ? 'ai.description' : 'ai.record_description')}
            >
                <div className="flex flex-col gap-sections">
                    {state.tokensUrl && <Tokens state={state} url={state.tokensUrl} />}
                    {state.clientsUrl && <Clients state={state} url={state.clientsUrl} />}
                </div>
            </Section>
        </div>
    );
}

/** A date of the list in the panel's time zone. */
function useDate() {
    const { panel } = usePage().props;
    return (text: string) => formatDate('date', text, { timeZone: panel.timezone })?.text ?? text;
}

/** What a grant lets a client do: its scopes, and the resources they cover or all of them. */
function grantText(t: Translator, grant: AiGrantSummary) {
    const scopes = grant.scopes.map((scope) => scopeText(t, scope)).join(', ');
    const resources = grant.resources ? grant.resources.join(', ') : t('ai.all_resources');
    return { scopes, resources };
}

/** The user's tokens, kept at `url`, with New token on their own page. */
function Tokens({ state, url: tokensUrl }: { state: AiAccessState; url: string }) {
    const t = useTranslator();
    const date = useDate();
    const { url } = usePage();
    const [creating, setCreating] = useState(false);
    const [revoking, setRevoking] = useState<AccessTokenItem | null>(null);
    // Back from the confirm page that New token asked for, the modal opens again, and the URL drops the query in place,
    // so that a reload or a step through the history doesn't open it once more. The URL changes once the page's own
    // reloads, such as its badges', have landed: each answers with the URL it was sent from, query and all.
    useEffect(() => {
        const current = new URL(url, window.location.origin);
        if (!state.newToken || !current.searchParams.has(RESUME)) return;
        setCreating(true);
        current.searchParams.delete(RESUME);
        let left = false;
        void afterRequests().then(() => {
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
        <FieldSet>
            <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 flex-col gap-1">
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
                    {state.tokens.map((token) => {
                        const { scopes, resources } = grantText(t, token.grant);
                        return (
                            <Item
                                key={token.id}
                                icon={<KeyRoundIcon className="size-4" />}
                                title={token.name}
                                badge={token.isExpired ? t('ai.tokens.expired') : undefined}
                                lines={[
                                    `${scopes} · ${resources}`,
                                    [
                                        t('ai.created_at', { date: date(token.createdAt) }),
                                        token.lastUsedAt
                                            ? t('ai.last_used_at', { date: date(token.lastUsedAt) })
                                            : t('ai.never_used'),
                                        token.isExpired
                                            ? null
                                            : t('ai.tokens.expires_at', { date: date(token.expiresAt) }),
                                    ]
                                        .filter(Boolean)
                                        .join(' · '),
                                ]}
                                onRevoke={() => setRevoking(token)}
                            />
                        );
                    })}
                </ul>
            )}
            {state.newToken && (
                <ResponsiveDialog open={creating} onOpenChange={setCreating} container={document.body}>
                    <ResponsiveDialogContent>
                        {creating && (
                            <NewToken url={tokensUrl} options={state.newToken} onDone={() => setCreating(false)} />
                        )}
                    </ResponsiveDialogContent>
                </ResponsiveDialog>
            )}
            <Revoke
                open={!!revoking}
                onClose={() => setRevoking(null)}
                title={t('ai.tokens.revoke_title')}
                description={t('ai.tokens.revoke_description', { name: revoking?.name ?? '' })}
                url={revoking && `${tokensUrl}/${encodeURIComponent(revoking.id)}`}
            />
        </FieldSet>
    );
}

/**
 * The AI clients connected to the user, at `url`, each marked with the identity provider that manages it, if one does.
 */
function Clients({ state, url }: { state: AiAccessState; url: string }) {
    const t = useTranslator();
    const date = useDate();
    const [revoking, setRevoking] = useState<AiClientItem | null>(null);

    return (
        <FieldSet>
            <div className="flex min-w-0 flex-col gap-1">
                <FieldLegend variant="label" className="mb-0">
                    {t('ai.clients.title')}
                </FieldLegend>
                <FieldDescription>{t('ai.clients.description')}</FieldDescription>
            </div>
            {state.clients.length === 0 ? (
                <p className="text-sm text-muted-foreground">{t('ai.clients.empty')}</p>
            ) : (
                <ul className="flex flex-col gap-2">
                    {state.clients.map((client) => {
                        const { scopes, resources } = grantText(t, client.grant);
                        return (
                            <Item
                                key={client.id}
                                icon={
                                    client.logoUrl ? (
                                        <img src={client.logoUrl} alt="" className="size-4 rounded-sm" />
                                    ) : (
                                        <BotIcon className="size-4" />
                                    )
                                }
                                title={client.name}
                                badge={
                                    client.issuer ? t('ai.clients.managed_by', { issuer: client.issuer }) : undefined
                                }
                                lines={[
                                    `${scopes} · ${resources}`,
                                    [
                                        client.host,
                                        t('ai.clients.connected_at', { date: date(client.connectedAt) }),
                                        client.lastUsedAt
                                            ? t('ai.last_used_at', { date: date(client.lastUsedAt) })
                                            : t('ai.never_used'),
                                    ]
                                        .filter(Boolean)
                                        .join(' · '),
                                ]}
                                onRevoke={() => setRevoking(client)}
                            />
                        );
                    })}
                </ul>
            )}
            <Revoke
                open={!!revoking}
                onClose={() => setRevoking(null)}
                title={t('ai.clients.revoke_title')}
                description={t('ai.clients.revoke_description', { name: revoking?.name ?? '' })}
                url={revoking && `${url}/${encodeURIComponent(revoking.id)}`}
            />
        </FieldSet>
    );
}

/** A token or a client of the list: its name, a badge, its lines of detail, and Revoke. */
function Item(props: { icon: ReactNode; title: string; badge?: string; lines: string[]; onRevoke: () => void }) {
    const t = useTranslator();
    return (
        <li className="flex items-start gap-3 rounded-md border px-3 py-2">
            <span className="mt-0.5 text-muted-foreground" aria-hidden>
                {props.icon}
            </span>
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="truncate text-sm font-medium">{props.title}</span>
                    {props.badge && <Badge variant="outline">{props.badge}</Badge>}
                </div>
                {props.lines.map((line) => (
                    <span key={line} className="text-xs text-muted-foreground">
                        {line}
                    </span>
                ))}
            </div>
            <Button variant="ghost" size="sm" onClick={props.onRevoke} aria-label={`${t('ai.revoke')} ${props.title}`}>
                {t('ai.revoke')}
            </Button>
        </li>
    );
}

function Revoke(props: { open: boolean; onClose: () => void; title: string; description: string; url: string | null }) {
    const t = useTranslator();
    return (
        <AlertDialog open={props.open} onOpenChange={(open) => !open && props.onClose()} container={document.body}>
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
                        variant="destructive"
                        className="h-control"
                        onClick={() => {
                            const url = props.url;
                            if (url) void afterRequests().then(() => router.delete(url, VISIT));
                            props.onClose();
                        }}
                    >
                        {t('ai.revoke')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

/**
 * New token: its name, its scopes, Read ticked first, its resources, all of them or a chosen set, and its lifetime.
 * The answer alone holds the token, which the modal then shows once with the panel's MCP URL. A user who hasn't
 * confirmed it's them recently goes to the confirm page, which returns here with the modal open again.
 */
function NewToken({ url, options, onDone }: { url: string; options: NewAccessTokenOptions; onDone: () => void }) {
    const t = useTranslator();
    const id = useId();
    const [name, setName] = useState('');
    const [scopes, setScopes] = useState<string[]>(options.scopes.includes('read') ? ['read'] : []);
    const [chosen, setChosen] = useState<string[] | null>(null);
    const [days, setDays] = useState(String(options.defaultExpiresInDays));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [pending, setPending] = useState(false);
    const [created, setCreated] = useState<CreatedAccessToken | null>(null);

    if (created) return <CreatedToken created={created} onDone={onDone} />;

    const toggle = (list: string[], value: string, on: boolean) =>
        on ? [...list, value] : list.filter((item) => item !== value);

    const submit = async () => {
        if (chosen?.length === 0) {
            setErrors({ resources: t('ai.tokens.resources_required') });
            return;
        }
        setPending(true);
        setErrors({});
        await afterRequests();
        try {
            const response = await http.getClient().request({
                method: 'post',
                url,
                data: { name, scopes, resources: chosen ?? [], expiresInDays: Number(days) },
                headers: { Accept: 'application/json' },
            });
            setCreated(JSON.parse(response.data) as CreatedAccessToken);
            // The list shows the new token behind the modal, which keeps its plain text out of the page's props.
            router.reload({ only: ['aiAccess'] });
        } catch (failure) {
            const status = failure instanceof HttpResponseError ? failure.response.status : 0;
            // The session's lock answers 423 too, with `Retry-After`.
            if (status === 423 && failure instanceof HttpResponseError && !failure.response.headers['retry-after']) {
                router.visit(options.confirmUrl);
                return;
            }
            if (status === 422 && failure instanceof HttpResponseError) {
                const body = JSON.parse(failure.response.data) as { errors?: Record<string, string | string[]> };
                setErrors(
                    Object.fromEntries(
                        Object.entries(body.errors ?? {}).map(([field, messages]) => [
                            field,
                            Array.isArray(messages) ? (messages[0] ?? '') : messages,
                        ]),
                    ),
                );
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
                                    onCheckedChange={(on) => setScopes(toggle(scopes, scope, on === true))}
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
                    <FieldSet data-invalid={!!errors.resources}>
                        <FieldLegend variant="label" id={`${id}-resources`}>
                            {t('ai.tokens.resources')}
                        </FieldLegend>
                        <RadioGroup
                            value={chosen ? 'chosen' : 'all'}
                            onValueChange={(value) => setChosen(value === 'chosen' ? [] : null)}
                            aria-labelledby={`${id}-resources`}
                        >
                            <Choice id={`${id}-all`} value="all" label={t('ai.all_resources')} />
                            <Choice id={`${id}-chosen`} value="chosen" label={t('ai.tokens.chosen_resources')} />
                        </RadioGroup>
                        {chosen && (
                            <div className="flex flex-col gap-2 ps-6" role="group" aria-labelledby={`${id}-chosen`}>
                                {options.resources.map((resource) => (
                                    <Field key={resource.value} orientation="horizontal">
                                        <Checkbox
                                            id={`${id}-resource-${resource.value}`}
                                            checked={chosen.includes(resource.value)}
                                            onCheckedChange={(on) =>
                                                setChosen(toggle(chosen, resource.value, on === true))
                                            }
                                        />
                                        <FieldLabel
                                            htmlFor={`${id}-resource-${resource.value}`}
                                            className="font-normal"
                                        >
                                            {resource.label}
                                        </FieldLabel>
                                    </Field>
                                ))}
                            </div>
                        )}
                        <FieldError>{errors.resources}</FieldError>
                    </FieldSet>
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
                                <Choice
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

/** A radio of New token, beside its label. */
function Choice({ id, value, label }: { id: string; value: string; label: string }) {
    return (
        <Field orientation="horizontal" className="w-auto">
            <RadioGroupItem id={id} value={value} />
            <FieldLabel htmlFor={id} className="font-normal">
                {label}
            </FieldLabel>
        </Field>
    );
}

/** The token just created, shown once to copy, with the panel's MCP URL that a client connects to with it. */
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
                {copyable('mcp', t('ai.mcp_url'), created.mcpUrl)}
            </FieldGroup>
            <DialogFooter>
                <Button className={cn('h-control', colorClass('primary', 'solid'))} onClick={onDone}>
                    {t('ai.tokens.done')}
                </Button>
            </DialogFooter>
        </>
    );
}
