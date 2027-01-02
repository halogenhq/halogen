<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const DiscussionSheet = lazyPart(() => import('./discussion-sheet.svelte'), 'DiscussionSheet');
</script>

<script lang="ts">
    import type { Discussion } from '@halogenhq/core';
    import { fetchThread, lastSeenKey, readLastSeen } from '@halogenhq/core/discussions';
    import { usePage } from '@inertiajs/svelte';
    import MessageCircleIcon from '@lucide/svelte/icons/message-circle';
    import { Button } from '@/components/patterns/button';
    import { useSidePanel } from '@/components/patterns/side-panel';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import Portal from '@/components/portal.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The count starts after the newest message that the user saw in this browser, and the server counts it only once the
    // discussion's newest message is one the user hasn't seen. Below `sm` the button keeps its icon and its count alone, so
    // that the page's own actions keep their room on a phone.
    let { discussion }: { discussion: Discussion } = $props();

    const t = useTranslator();
    const page = usePage();
    const seenKey = $derived(lastSeenKey(page.props, discussion.url));
    const panel = useSidePanel('discussion', () => ({
        title: t('discussions.title'),
        isSheet: true,
    }));
    let unread = $state(0);

    $effect(() => {
        const { url, latest } = discussion;
        const seen = panel.isOpen ? null : readLastSeen(seenKey);
        if (panel.isOpen || !latest || latest === seen) {
            unread = 0;
            return;
        }
        const controller = new AbortController();
        fetchThread(url, { seen }, controller.signal).then(
            (thread) => (unread = thread.unread),
            () => {},
        );
        return () => controller.abort();
    });
</script>

<!-- As the header's other actions. A phone's icon alone is as wide. -->
<Button
    class="max-sm:min-w-9"
    variant="outline"
    size="lg"
    aria-expanded={panel.isOpen}
    aria-label={unread > 0 ? t('discussions.button_unread', { count: unread }) : undefined}
    onclick={panel.open}
>
    <MessageCircleIcon aria-hidden="true" /><span class="max-sm:sr-only">
        {t('discussions.button')}
    </span>{#if unread > 0}
        <StatusBadge aria-hidden="true">{unread}</StatusBadge>
    {/if}
</Button>
<Portal to={panel.target}>
    <Suspense><DiscussionSheet {discussion} {seenKey} /></Suspense>
</Portal>
