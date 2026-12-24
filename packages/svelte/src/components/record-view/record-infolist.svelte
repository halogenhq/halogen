<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    // Only an infolist with translatable entries shows it.
    const InfolistLocaleSwitcher = lazyPart(chunks.infolistLocaleSwitcher, 'InfolistLocaleSwitcher');
</script>

<script lang="ts">
    import { recordUrl, type ActionView, type EntryAction, type Infolist } from '@halogenhq/core';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { RecordActions } from '@/components/actions/record-actions';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { RecordViewProps } from './place';

    // The entries' suffix actions and the sections' header actions run on the record as its page's header actions do.
    let {
        resource,
        infolist,
        record,
        entryUrls,
        lazyEntries,
        fillsPage,
        after,
    }: RecordViewProps & { infolist: Infolist } = $props();
    const panel = usePanel();
    const base = $derived(`${panel.current.path}/${resource.slug}`);
    const runner = useActionRunner(() => ({
        slug: resource.slug,
        resourceUrl: base,
        uploads: { resource: resource.slug },
    }));
</script>

<!-- The page's header already binds the action's keys, which a second binding would take from it. -->
{#snippet recordAction({ action, state }: EntryAction, view: ActionView, inline?: boolean)}
    {#if state}
        <RecordActions
            items={[{ ...action, keyBindings: undefined }]}
            states={{ [action.name]: state }}
            {resource}
            {record}
            recordUrl={recordUrl(base, resource, record)}
            resourceUrl={base}
            {runner}
            {view}
            {inline}
        />
    {/if}
{/snippet}

{#snippet suffixAction(entry: EntryAction)}
    {@render recordAction(entry, entry.action.icon ? 'iconButton' : 'link', true)}
{/snippet}

{#snippet headerAction(entry: EntryAction)}{@render recordAction(entry, 'button')}{/snippet}

{#if infolist.locales && fillsPage}
    <Suspense>
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-8 w-48" />{/snippet}
        <InfolistLocaleSwitcher locales={infolist.locales} />
    </Suspense>
{/if}
<InfolistRenderer {infolist} {record} {entryUrls} {lazyEntries} {suffixAction} {headerAction} {fillsPage} {after} />
<ActionRunnerModal {runner} />
