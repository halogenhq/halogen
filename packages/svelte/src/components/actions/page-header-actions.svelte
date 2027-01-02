<script lang="ts">
    import type { ActionItem, ActionRecord, RecordActionState } from '@halogenhq/core';
    import { pageRecord } from '@halogenhq/core/action-items';
    import type { Snippet } from 'svelte';
    import { HeaderActions } from '@/components/actions/header-actions';
    import RecordLessActions from '@/components/actions/record-less-actions.svelte';

    // The actions of a page's header, which run on the record of a record page.
    let {
        record,
        ...props
    }: {
        actions: ActionItem[];
        states: Record<string, RecordActionState>;
        controls?: Snippet;
        record?: ActionRecord;
    } = $props();
</script>

{#if record}
    <HeaderActions {...pageRecord(record)} {...props} choice="auto" />
{:else}
    <RecordLessActions {...props} />
{/if}
