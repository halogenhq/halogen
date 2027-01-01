<script module lang="ts">
    import type { LucideIcon } from '@lucide/svelte';
    import FingerprintIcon from '@lucide/svelte/icons/fingerprint';
    import MailIcon from '@lucide/svelte/icons/mail';
    import SmartphoneIcon from '@lucide/svelte/icons/smartphone';

    // Of each built-in provider. A host's provider shows its label alone.
    const ICONS = new Map<string, LucideIcon>([
        ['app', SmartphoneIcon],
        ['email', MailIcon],
        ['passkey', FingerprintIcon],
    ]);
</script>

<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { ON_CARD, WRAPS } from '@/components/auth-link';
    import { Button } from '@/components/patterns/button';
    import { FieldSeparator } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    let {
        url,
        providers,
        onChoose,
    }: { url: string; providers: { id: string; label: string }[]; onChoose?: () => void } = $props();
    const t = useTranslator();
</script>

{#if providers.length > 0}
    <nav aria-label={t('auth.multi_factor.challenge.methods')} class="flex flex-col gap-4">
        <FieldSeparator class={ON_CARD}>{t('auth.multi_factor.challenge.methods')}</FieldSeparator>
        <div class="flex flex-col gap-2">
            {#each providers as { id, label } (id)}
                {const MethodIcon = $derived(ICONS.get(id))}
                <Button variant="outline" class={WRAPS} onclick={() => onChoose?.()}>
                    {#snippet render({ props })}
                        <Link {...props} href={`${url}?${new URLSearchParams({ provider: id })}`} replace>
                            {#if MethodIcon}<MethodIcon aria-hidden="true" />{/if}
                            {label}
                        </Link>
                    {/snippet}
                </Button>
            {/each}
        </div>
    </nav>
{/if}
