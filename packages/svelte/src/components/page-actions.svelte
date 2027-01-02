<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const PageHeaderActions = lazyPart(chunks.headerActions, 'PageHeaderActions');
    const DiscussionButton = lazyPart(chunks.discussionButton, 'DiscussionButton');
</script>

<script lang="ts">
    import type { PagesShowProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import DiscussionPlaceholder from '@/components/discussions/discussion-placeholder.svelte';
    import Suspense from '@/components/suspense.svelte';

    // The header's actions of a schema page.
    const page = usePage<PagesShowProps>();
    const discussion = $derived(page.props.discussion);
</script>

{#snippet controls()}
    {#if discussion}
        <Suspense>
            <DiscussionButton {discussion} />
            {#snippet fallback()}<DiscussionPlaceholder />{/snippet}
        </Suspense>
    {/if}
{/snippet}

<Suspense>
    <PageHeaderActions
        actions={page.props.page.headerActions ?? []}
        states={page.props.actionStates ?? {}}
        record={page.props.actionRecord}
        controls={discussion ? controls : undefined}
    />
</Suspense>
