<script module lang="ts">
    import { translator, type OauthAuthorizeProps, type SharedProps } from '@halogenhq/core';
    import AuthLayout from '@/layouts/auth-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: OauthAuthorizeProps & SharedProps): PageLayout => {
        const t = translator(props);
        const client = props.client.name;
        return [
            AuthLayout,
            {
                title: t('oauth.consent.title', { client }),
                description: t(props.isStepUp ? 'oauth.consent.step_up' : 'oauth.consent.description', { client }),
            },
        ];
    };
</script>

<script lang="ts">
    import { clientSite } from '@halogenhq/core/ai-access';
    import { router } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { Narrowing, toggled } from '@/components/narrowing';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
    import { Checkbox } from '@/components/ui/checkbox';
    import {
        Field,
        FieldContent,
        FieldDescription,
        FieldGroup,
        FieldLabel,
        FieldLegend,
        FieldSet,
    } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // A logged-in user lets a client act as them at one of the panel's servers, its MCP server or its HTTP API. Allow and
    // Deny both post the answer, and the server sends the browser back to the client.
    let {
        url,
        request,
        client,
        server,
        redirectUri,
        scopes,
        resources,
        selectedResources,
        tenantOptions,
        selectedTenants,
    }: OauthAuthorizeProps = $props();
    const t = useTranslator();
    const id = $props.id();
    const site = $derived(clientSite(client));
    let ticked = $state.raw(untrack(() => scopes.map((scope) => scope.scope)));
    let chosenResources = $state.raw(untrack(() => (selectedResources.length > 0 ? selectedResources : null)));
    let chosenTenants = $state.raw(untrack(() => selectedTenants ?? null));
    let pending = $state<'allow' | 'deny'>();
    const canAllow = $derived(ticked.length > 0 && chosenResources?.length !== 0 && chosenTenants?.length !== 0);

    function answer(allow: boolean) {
        pending = allow ? 'allow' : 'deny';
        router.post(
            url,
            { request, allow, scopes: ticked, resources: chosenResources ?? [], tenants: chosenTenants ?? [] },
            { onFinish: () => (pending = undefined) },
        );
    }
</script>

<div class="flex items-center gap-3">
    <Avatar size="lg">
        {#if client.logoUri}<AvatarImage src={client.logoUri} alt="" referrerpolicy="no-referrer" />{/if}
        <AvatarFallback>{client.name.slice(0, 2).toUpperCase()}</AvatarFallback>
    </Avatar>
    <div class="flex min-w-0 flex-col">
        <span class="font-medium wrap-anywhere">{client.name}</span>
        {#if site}
            <a
                href={site}
                target="_blank"
                rel="noopener noreferrer"
                class="w-fit text-sm wrap-anywhere text-muted-foreground underline underline-offset-4 hover:text-foreground"
            >
                {client.host}
            </a>
        {:else}
            <span class="text-sm wrap-anywhere text-muted-foreground">{client.host}</span>
        {/if}
    </div>
</div>
<p class="text-sm text-muted-foreground">{t('oauth.consent.host', { host: client.host })}</p>
<p class="text-sm text-muted-foreground">{t('oauth.consent.server', { server: server.label })}</p>
<FieldGroup>
    <FieldSet class="pointer-coarse:gap-6">
        <FieldLegend variant="label">{t('oauth.consent.scopes')}</FieldLegend>
        {#each scopes as { scope, label, isGranted } (scope)}
            <Field orientation="horizontal">
                <Checkbox
                    id={`${id}-scope-${scope}`}
                    bind:checked={() => ticked.includes(scope), (on) => (ticked = toggled(ticked, scope, on === true))}
                    disabled={isGranted || pending !== undefined}
                />
                <FieldContent>
                    <FieldLabel for={`${id}-scope-${scope}`} class="font-normal">{label}</FieldLabel>
                    {#if isGranted}<FieldDescription>{t('oauth.consent.granted')}</FieldDescription>{/if}
                </FieldContent>
            </Field>
        {/each}
    </FieldSet>
    {#if resources.length > 0}
        <Narrowing
            id={`${id}-resource`}
            legend={t('oauth.consent.resources')}
            all={t('oauth.consent.all_resources')}
            some={t('oauth.consent.chosen_resources')}
            options={resources.map(({ slug, label }) => ({ value: slug, label }))}
            bind:chosen={chosenResources}
            disabled={pending !== undefined}
        />
    {/if}
    {#if tenantOptions?.length}
        <Narrowing
            id={`${id}-tenant`}
            legend={t('oauth.consent.tenants')}
            all={t('oauth.consent.all_tenants')}
            some={t('oauth.consent.chosen_tenants')}
            options={tenantOptions}
            bind:chosen={chosenTenants}
            disabled={pending !== undefined}
        />
    {/if}
</FieldGroup>
<p class="text-sm break-all text-muted-foreground">{t('oauth.consent.redirect', { uri: redirectUri })}</p>
<div class="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
    <Button variant="outline" disabled={pending !== undefined} onclick={() => answer(false)}>
        {t('oauth.consent.deny')}
    </Button>
    <SubmitButton
        pending={pending === 'allow'}
        disabled={!canAllow || pending !== undefined}
        onclick={() => answer(true)}
    >
        {t('oauth.consent.allow')}
    </SubmitButton>
</div>
