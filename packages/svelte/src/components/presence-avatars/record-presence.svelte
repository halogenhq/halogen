<script lang="ts">
    import { useTranslator } from '@/lib/i18n';
    import type { Presence } from '@/lib/use-field-focus.svelte';
    import PresenceAvatars from './presence-avatars.svelte';

    let { presence }: { presence: Presence } = $props();
    const t = useTranslator();
    const members = $derived(presence.snapshot.current.members);
</script>

{#if members.length > 0}
    <div class="flex items-center gap-2 text-sm text-muted-foreground">
        <PresenceAvatars {members} label={t('realtime.also_here')} />
        <span>{t('realtime.also_here')}</span>
    </div>
{/if}
