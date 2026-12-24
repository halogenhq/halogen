<script lang="ts">
    import type { FormScene } from '@halogenhq/conformance/scene';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { useFormStore } from '@/lib/use-form-store.svelte';
    import OpenedScene from './opened-scene.svelte';

    let { scene }: { scene: FormScene } = $props();
    const isNew = $derived(scene.operation === 'create');
    const store = useFormStore(() => ({
        components: scene.form.components,
        operation: scene.operation,
        record: isNew ? undefined : scene.record,
        errors: scene.props?.errors,
        live: scene.props?.live,
        actions: { url: '/admin/posts/form-actions', action: 'create', states: scene.props?.formActions ?? {} },
    }));
</script>

{#snippet form()}
    <FormRenderer
        {store}
        resourceUrl="/admin/posts"
        columns={scene.form.columns}
        optionLabels={scene.props?.optionLabels}
        entryUrls={scene.props?.entryUrls}
        recordKey={isNew ? undefined : '1'}
        files={{
            target: { resource: 'posts', record: isNew ? undefined : '1' },
            urls: scene.props?.fileUrls,
            downloadUrls: scene.props?.downloadUrls,
            details: scene.props?.fileDetails,
        }}
        tableOfContents={scene.form.tableOfContents}
    />
{/snippet}

{#if scene.open}<OpenedScene field={scene.open} children={form} />{:else}{@render form()}{/if}
