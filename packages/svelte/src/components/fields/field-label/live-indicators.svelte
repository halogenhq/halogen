<script lang="ts">
    import type { LiveFields } from '@halogenhq/core/realtime';
    import { Button } from '@/components/patterns/button';
    import { PresenceAvatars } from '@/components/presence-avatars';
    import { useTranslator } from '@/lib/i18n';

    // `label` names the group. When another user saved a value that conflicts with the user's, a button opens the choice
    // of the value to keep.
    let { live, id, label }: { live: LiveFields; id: string; label: string } = $props();
    const t = useTranslator();
    const conflict = $derived(live.conflictOf(id));
</script>

<PresenceAvatars members={live.focusedOn(id)} size="sm" label={t('realtime.in_field', { label })} />
{#if conflict}
    <Button type="button" variant="outline" size="xs" onclick={live.review}>
        {t('realtime.saved_value', { name: conflict.by?.name ?? t('realtime.someone') })}
    </Button>
{/if}
