<script lang="ts">
    import { AUTH_LINKS, AuthLinkButton } from '@/components/auth-link';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // The user's other factors in the dialog, whose page has them as buttons.
    let { providers, onChoose }: { providers: { id: string; label: string }[]; onChoose: (provider: string) => void } =
        $props();
    const t = useTranslator();
    const id = $props.id();
</script>

{#if providers.length > 0}
    <nav aria-labelledby={id} class={cn(AUTH_LINKS, 'items-start')}>
        <p {id} class="text-sm text-muted-foreground">{t('auth.multi_factor.challenge.methods')}</p>
        {#each providers as provider (provider.id)}
            <AuthLinkButton class="self-start" onclick={() => onChoose(provider.id)}>{provider.label}</AuthLinkButton>
        {/each}
    </nav>
{/if}
