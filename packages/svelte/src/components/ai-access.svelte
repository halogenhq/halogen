<script lang="ts">
    import type { AiAccessState } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import AiClients from '@/components/ai-access/clients.svelte';
    import AiTokens from '@/components/ai-access/tokens.svelte';
    import { sectionId } from '@/components/fields/section.svelte';
    import { Section } from '@/components/patterns/section';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // The state is the page's own without one: the page sends no `aiAccess` prop in a panel that keeps no personal access
    // tokens and has no OAuth server. On another user's View page, an admin sees and revokes the user's tokens and
    // clients, and creates none.
    let { state: given }: { state?: AiAccessState } = $props();
    const page = usePage<{ aiAccess?: AiAccessState | null }>();
    const access = $derived(given ?? page.props.aiAccess);
    const t = useTranslator();
</script>

{#if access}
    <!-- A region, which a page reaches among its others. The user's own sits on their profile, beside its heading as the
    profile's sections do. -->
    <Section
        id={sectionId(t('ai.title'))}
        role="region"
        aside={access.isOwn}
        title={t('ai.title')}
        description={access.isOwn ? t('ai.description') : undefined}
    >
        <div
            class={cn(
                '-mx-(--card-spacing) -mb-(--card-spacing) flex flex-col divide-y',
                access.isOwn ? '-mt-(--card-spacing)' : 'border-t',
            )}
        >
            {#if access.tokensUrl}<AiTokens state={access} url={access.tokensUrl} />{/if}
            {#if access.clientsUrl}<AiClients state={access} url={access.clientsUrl} />{/if}
        </div>
    </Section>
{/if}
