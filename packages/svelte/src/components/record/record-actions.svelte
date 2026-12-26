<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const DiscussionButton = lazyPart(chunks.discussionButton, 'DiscussionButton');
</script>

<script lang="ts">
    import type { ResourcesEditProps, ResourcesViewProps, WithOnceProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { HeaderActions } from '@/components/actions/header-actions';
    import DiscussionPlaceholder from '@/components/discussions/discussion-placeholder.svelte';
    import RecordNavigation from '@/components/record-navigation.svelte';
    import Suspense from '@/components/suspense.svelte';

    // The header's actions of a record's View or Edit page.
    let { place }: { place: 'view' | 'edit' } = $props();
    const page = usePage<WithOnceProps<ResourcesViewProps | ResourcesEditProps, 'resource'>>();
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

<HeaderActions
    resource={page.props.resource}
    record={page.props.record}
    actions={page.props.headerActions}
    states={page.props.actionStates}
    choice={place === 'view' ? 'edit' : 'outlined'}
    controls={discussion ? controls : undefined}
/>
<RecordNavigation resource={page.props.resource} page={place} />
