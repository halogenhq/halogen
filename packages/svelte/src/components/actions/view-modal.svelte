<script module lang="ts">
    import type { Action, RecordView } from '@halogenhq/core';
    import { chunks } from '@/components/actions/action-chunks';
    import { lazyPart } from '@/lib/lazy';

    const RecordViewModal = lazyPart(chunks.view, 'RecordViewModal');

    export type ViewModalProps = {
        // The URL of the record's resource, under which the record's `record-view` answers what the modal shows.
        resourceUrl: string;
        recordKey: string;
        // The record's title as its row shows it, which the heading names while the record loads.
        record?: string;
        // Whose words, width and slide-over the modal takes. A row that previews its record has none.
        action?: Action;
        // Bindable.
        open: boolean;
        // Once the modal has closed and its animation has ended.
        onClosed: () => void;
        // Where the focus returns when the modal closes, or `null` for UI SDK's own return.
        finalFocus: () => HTMLElement | null;
    };
</script>

<script lang="ts">
    import { router } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useJson } from '@/lib/http.svelte';

    // The record's View page in a modal, for a `ViewAction` that opens in one or a row that previews its record: the
    // record's `record-view` endpoint answers its infolist with every lazy section's entries, or its form read-only,
    // under the policy's `view`. The read starts as the modal opens, beside the modal's code rather than after it. When
    // it doesn't answer, the user goes to the page instead.
    let { resourceUrl, recordKey, open = $bindable(), ...props }: ViewModalProps = $props();
    const url = $derived(`${resourceUrl}/${encodeURIComponent(recordKey)}`);
    const view = useJson<RecordView>(() => `${url}/record-view`);

    $effect(() => {
        if (view.error !== undefined) router.visit(url);
    });
</script>

<Suspense><RecordViewModal {...props} view={view.data} bind:open /></Suspense>
