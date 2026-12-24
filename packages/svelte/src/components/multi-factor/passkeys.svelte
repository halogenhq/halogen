<script lang="ts">
    import type { RegisteredPasskey } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import KeyRoundIcon from '@lucide/svelte/icons/key-round';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import CredentialRow from '@/components/credential-row.svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { useTranslator } from '@/lib/i18n';
    import { useDay } from '@/lib/use-day';
    import AddPasskey from './add-passkey.svelte';
    import Factor from './factor.svelte';
    import { VISIT } from './visit.svelte';

    let { base, passkeys, confirmUrl }: { base: string; passkeys: RegisteredPasskey[]; confirmUrl: string } = $props();
    const t = useTranslator();
    const day = useDay();
    let adding = $state(false);
    let removing = $state(false);
    // Kept as its dialog closes, whose words name it.
    let removed = $state.raw<RegisteredPasskey>();

    const line = (passkey: RegisteredPasskey) =>
        [
            t('auth.multi_factor.passkey.added_on', { date: day(passkey.createdAt) }),
            passkey.lastUsedAt && t('auth.multi_factor.passkey.last_used', { date: day(passkey.lastUsedAt) }),
        ]
            .filter(Boolean)
            .join(' · ');

    function ask(passkey: RegisteredPasskey) {
        removed = passkey;
        removing = true;
    }
    function remove() {
        if (removed) router.delete(`${base}/passkeys/${encodeURIComponent(removed.id)}`, VISIT);
    }
</script>

{#snippet registered()}
    <ul class="mt-2 flex flex-col gap-2">
        {#each passkeys as passkey (passkey.id)}
            <CredentialRow
                class="rounded-lg border px-3 py-2"
                title={passkey.name}
                lines={[line(passkey)]}
                action={t('auth.multi_factor.passkey.remove')}
                onAction={() => ask(passkey)}
            />
        {/each}
    </ul>
{/snippet}

<Factor
    title={t('auth.multi_factor.passkey.label')}
    description={t('auth.multi_factor.passkey.description')}
    isEnabled={passkeys.length > 0}
    details={passkeys.length > 0 ? registered : undefined}
>
    {#snippet icon()}<KeyRoundIcon class="size-4" />{/snippet}
    <Button variant="outline" onclick={() => (adding = true)}>{t('auth.multi_factor.passkey.add')}</Button>
    <ResponsiveDialog bind:open={adding}>
        <ResponsiveDialogContent>
            <AddPasskey {base} {confirmUrl} onDone={() => (adding = false)} />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
    <ConfirmDialog
        bind:open={removing}
        title={t('auth.multi_factor.passkey.remove_heading', { name: removed?.name ?? '' })}
        description={t('auth.multi_factor.passkey.remove_description')}
        submit={t('auth.multi_factor.passkey.remove')}
        danger
        onConfirm={remove}
    />
</Factor>
