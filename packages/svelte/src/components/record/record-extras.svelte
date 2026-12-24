<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    // Only a user's View page, for an admin who may revoke their AI access, draws it.
    const AiAccess = lazyPart(chunks.AiAccess, 'AiAccess');
</script>

<script lang="ts">
    import type { ResourcesViewProps } from '@halogenhq/core';
    import { ActivitySection } from '@/components/activity-timeline';
    import BrowserSuspense from '@/components/browser-suspense.svelte';

    // The AI access of the user whom the record is, and the record's timeline. They wait for the code that draws the
    // record, which would push them down the page as it lands.
    let {
        code,
        aiAccess,
        hasActivity,
        activityUrl,
    }: Pick<ResourcesViewProps, 'aiAccess' | 'hasActivity' | 'activityUrl'> & { code: Promise<unknown> } = $props();
</script>

{#if aiAccess || hasActivity}
    <BrowserSuspense>
        {#await code then}
            {#if aiAccess}<AiAccess state={aiAccess} />{/if}
            {#if hasActivity}<ActivitySection url={activityUrl} />{/if}
        {/await}
    </BrowserSuspense>
{/if}
