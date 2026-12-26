<script lang="ts">
    import MessageCircleIcon from '@lucide/svelte/icons/message-circle';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // The `DiscussionButton` until its code has loaded, as wide, so that the page's heading keeps its room.
    const t = useTranslator();
</script>

<Button class="max-sm:min-w-9" variant="outline" size="lg" disabled>
    <MessageCircleIcon aria-hidden="true" /><span class="max-sm:sr-only">{t('discussions.button')}</span>
</Button>
