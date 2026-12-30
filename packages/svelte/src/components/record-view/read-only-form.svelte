<script lang="ts">
    import { recordKey } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useFormStore } from '@/lib/use-form-store.svelte';
    import type { RecordViewProps } from './place';

    let { resource, record, optionLabels, fileUrls, downloadUrls, fileDetails, entryUrls, fillsPage }: RecordViewProps =
        $props();
    const panel = usePanel();
    const page = usePage();
    const key = $derived(recordKey(resource, record));
    const store = useFormStore(() => ({
        components: resource.form.components,
        operation: 'view',
        record,
        entryStatesOn: 'view',
        locales: resource.form.locales,
        address: page.url,
    }));
</script>

<FormRenderer
    {store}
    resourceUrl={`${panel.current.path}/${resource.slug}`}
    {optionLabels}
    recordKey={key}
    {entryUrls}
    columns={resource.form.columns}
    files={{
        target: { resource: resource.slug, record: key },
        urls: fileUrls,
        downloadUrls,
        details: fileDetails,
    }}
    tableOfContents={resource.form.tableOfContents}
    {fillsPage}
/>
