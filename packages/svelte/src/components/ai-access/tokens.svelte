<script module lang="ts">
    // The confirm page returns to the profile with it, which opens New token again.
    const RESUME = 'new_token';
</script>

<script lang="ts">
    import type { AccessTokenItem, AiAccessState } from '@halogenhq/core';
    import { grantText } from '@halogenhq/core/ai-access';
    import { router } from '@inertiajs/svelte';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import CredentialRow from '@/components/credential-row.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { FieldDescription, FieldLegend, FieldSet } from '@/components/ui/field';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { useDay } from '@/lib/use-day';
    import { useResumed } from '@/lib/use-resumed.svelte';
    import { VISIT } from './grants';
    import NewToken from './new-token.svelte';

    let { state: access, url }: { state: AiAccessState; url: string } = $props();
    const t = useTranslator();
    const day = useDay();
    let creating = $state(false);
    let pending = $state(false);
    let revoking = $state(false);
    // Kept as its dialog closes, whose words name it.
    let revoked = $state.raw<AccessTokenItem>();
    useResumed(
        RESUME,
        () => !!access.newToken,
        () => (creating = true),
    );

    const lines = (token: AccessTokenItem) => [
        grantText(t, token.grant),
        [
            t('ai.created_at', { date: day(token.createdAt) }),
            token.lastUsedAt ? t('ai.last_used_at', { date: day(token.lastUsedAt) }) : t('ai.never_used'),
            token.isExpired ? null : t('ai.tokens.expires_at', { date: day(token.expiresAt) }),
        ]
            .filter(Boolean)
            .join(' · '),
    ];

    function ask(token: AccessTokenItem) {
        revoked = token;
        revoking = true;
    }
    function revoke() {
        if (revoked) router.delete(`${url}/${encodeURIComponent(revoked.id)}`, VISIT);
    }
</script>

<!-- A field set grows to its longest word, or to a name on one line, unless it is told not to. -->
<FieldSet class="min-w-0 gap-0 divide-y">
    <div class="flex flex-wrap items-start justify-between gap-3 px-(--card-spacing) py-4">
        <div class="flex min-w-0 flex-[1_1_12rem] flex-col gap-1">
            <FieldLegend variant="label" class="mb-0">{t('ai.tokens.title')}</FieldLegend>
            <FieldDescription>{t('ai.tokens.description')}</FieldDescription>
        </div>
        {#if access.newToken}
            <Button variant="outline" onclick={() => (creating = true)}>{t('ai.tokens.new')}</Button>
        {/if}
    </div>
    {#if access.tokens.length === 0}
        <EmptyState size="compact" title={t('ai.tokens.empty')} titleAs="p" />
    {:else}
        <ul class="flex flex-col divide-y">
            {#each access.tokens as token (token.id)}
                <CredentialRow
                    class="px-(--card-spacing) py-4"
                    title={token.name}
                    badge={token.isExpired ? t('ai.tokens.expired') : undefined}
                    lines={lines(token)}
                    action={t('ai.revoke')}
                    onAction={() => ask(token)}
                />
            {/each}
        </ul>
    {/if}
    {#if access.newToken}
        {const options = $derived(access.newToken)}
        <ResponsiveDialog bind:open={() => creating, (next) => pending || (creating = next)} container={body}>
            <ResponsiveDialogContent>
                <NewToken {url} {options} bind:pending onDone={() => (creating = false)} />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    {/if}
    <ConfirmDialog
        bind:open={revoking}
        title={t('ai.tokens.revoke_title')}
        description={t('ai.tokens.revoke_description', { name: revoked?.name ?? '' })}
        submit={t('ai.revoke')}
        danger
        onConfirm={revoke}
    />
</FieldSet>
