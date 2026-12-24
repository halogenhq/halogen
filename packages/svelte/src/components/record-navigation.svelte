<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const RecordNeighbours = lazyPart(chunks.recordNeighbours, 'RecordNeighbours');
</script>

<script lang="ts">
    import { listOf, type RecordNavigation as Neighbours, type Resource } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import WhenShown from '@/components/when-shown.svelte';

    // The records before and after the page's in the list that the user came from, on the same page of theirs, and the
    // record's place in it. A page that was opened from elsewhere has none. It ends the header's actions, where the
    // links stay under the pointer from one record to the next, whose actions may differ.
    let { resource, page: view }: { resource: Resource; page: 'view' | 'edit' } = $props();
    const page = usePage<{ recordNavigation?: Neighbours | null }>();
    const list = $derived(listOf(page.url));
</script>

{#snippet placeholder()}<Skeleton aria-hidden="true" class="h-8 w-22 @lg:w-36" />{/snippet}

{#if list !== undefined && !resource.withoutRecordNavigation}
    <!-- Without neighbours it would still take the gap between the header's actions. -->
    <div class="ms-auto shrink-0 empty:hidden">
        <WhenShown prop="recordNavigation" eager fallback={placeholder}>
            {#if page.props.recordNavigation}
                <Suspense fallback={placeholder}>
                    <RecordNeighbours neighbours={page.props.recordNavigation} {resource} page={view} {list} />
                </Suspense>
            {/if}
        </WhenShown>
    </div>
{/if}
