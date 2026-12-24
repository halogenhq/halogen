<script lang="ts">
    import type { AiAccessState, AiClientItem } from '@halogenhq/core';
    import { grantText } from '@halogenhq/core/ai-access';
    import { router } from '@inertiajs/svelte';
    import BotIcon from '@lucide/svelte/icons/bot';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import CredentialRow from '@/components/credential-row.svelte';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { FieldLegend, FieldSet } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useDay } from '@/lib/use-day';
    import { VISIT } from './grants';

    let { state: access, url }: { state: AiAccessState; url: string } = $props();
    const t = useTranslator();
    const day = useDay();
    let revoking = $state(false);
    // Kept as its dialog closes, whose words name it.
    let revoked = $state.raw<AiClientItem>();

    // An identity provider grants a client access to a server alone, which the item names.
    function managedBy(client: AiClientItem) {
        const issuer = client.servers.find((server) => server.issuer)?.issuer;
        return issuer ? t('ai.clients.managed_by', { issuer }) : undefined;
    }

    const lines = (client: AiClientItem) => [
        ...client.servers.map((server) => [server.label, grantText(t, server.grant)].join(' · ')),
        [
            client.host,
            t('ai.clients.connected_at', { date: day(client.connectedAt) }),
            client.lastUsedAt ? t('ai.last_used_at', { date: day(client.lastUsedAt) }) : t('ai.never_used'),
        ]
            .filter(Boolean)
            .join(' · '),
    ];

    function ask(client: AiClientItem) {
        revoked = client;
        revoking = true;
    }
    function revoke() {
        if (revoked) router.delete(`${url}/${encodeURIComponent(revoked.id)}`, VISIT);
    }
</script>

<FieldSet class="min-w-0 gap-0 divide-y">
    <div class="flex min-w-0 flex-col gap-1 px-(--card-spacing) py-4">
        <FieldLegend variant="label" class="mb-0">{t('ai.clients.title')}</FieldLegend>
    </div>
    {#if access.clients.length === 0}
        <EmptyState size="compact" title={t('ai.clients.empty')} titleAs="p" />
    {:else}
        <ul class="flex flex-col divide-y">
            {#each access.clients as client (client.id)}
                <CredentialRow
                    class="px-(--card-spacing) py-4"
                    title={client.name}
                    badge={managedBy(client)}
                    lines={lines(client)}
                    action={t('ai.revoke')}
                    onAction={() => ask(client)}
                >
                    {#snippet icon()}
                        {#if client.logoUrl}
                            <img src={client.logoUrl} alt="" class="size-4 rounded-sm" />
                        {:else}
                            <BotIcon class="size-4" />
                        {/if}
                    {/snippet}
                </CredentialRow>
            {/each}
        </ul>
    {/if}
    <ConfirmDialog
        bind:open={revoking}
        title={t('ai.clients.revoke_title')}
        description={t('ai.clients.revoke_description', { name: revoked?.name ?? '' })}
        submit={t('ai.revoke')}
        danger
        onConfirm={revoke}
    />
</FieldSet>
