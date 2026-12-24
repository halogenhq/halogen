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
    const store = useFormStore(() => ({
        components: resource.form.components,
        operation: 'view',
        record,
        locales: resource.form.locales,
        address: page.url,
    }));
</script>

<FormRenderer
    {store}
    resourceUrl={`${panel.current.path}/${resource.slug}`}
    {optionLabels}
    {entryUrls}
    columns={resource.form.columns}
    files={{
        target: { resource: resource.slug, record: recordKey(resource, record) },
        urls: fileUrls,
        downloadUrls,
        details: fileDetails,
    }}
    tableOfContents={resource.form.tableOfContents}
    {fillsPage}
/>
