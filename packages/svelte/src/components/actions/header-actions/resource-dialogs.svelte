<script module lang="ts">
    import { chunks } from '@/components/actions/action-chunks';
    import { lazyPart } from '@/lib/lazy';

    const ImportDialog = lazyPart(chunks.import, 'ImportDialog');
    const ExportDialog = lazyPart(chunks.export, 'ExportDialog');
</script>

<script lang="ts">
    import { listUrl } from '@halogenhq/core';
    import Suspense from '@/components/suspense.svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { ResourceActionRunner } from './use-resource-actions.svelte';

    // The import's and the export's dialogs.
    let { actions }: { actions: ResourceActionRunner } = $props();
    const panel = usePanel();
    const { resource, base, url, opening, importing, exporting } = $derived(actions);
</script>

{#key opening}
    {#if resource.table.importer && importing}
        <Suspense>
            <ImportDialog
                importer={resource.table.importer}
                url={`${base}/imports`}
                resourceUrl={base}
                slug={resource.slug}
                label={resource.pluralModelLabel}
                action={importing.action}
                bind:open={() => importing.open, (open) => (actions.importing = { ...importing, open })}
            />
        </Suspense>
    {/if}
    {#if resource.table.exporter && exporting}
        <Suspense>
            <ExportDialog
                exporter={resource.table.exporter}
                url={`${url ?? listUrl(panel.current.path, resource)}/exports`}
                resourceUrl={base}
                label={resource.pluralModelLabel}
                action={exporting.action}
                keys={exporting.keys}
                except={exporting.except}
                count={exporting.count}
                bind:open={
                    () => true,
                    (open) => {
                        if (!open) actions.exporting = undefined;
                    }
                }
            />
        </Suspense>
    {/if}
{/key}
