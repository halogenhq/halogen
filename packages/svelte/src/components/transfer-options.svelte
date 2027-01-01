<script lang="ts">
    import type { Component, FormStore, OptionLabels } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { useFormStore } from '@/lib/use-form-store.svelte';

    // The options that an export or an import asks for, in the dialog's form beside its own fields.
    let {
        components,
        optionLabels,
        url,
        resourceUrl,
        onStore,
    }: {
        components: Component[];
        // The labels of the choices that the fields start with.
        optionLabels?: OptionLabels;
        // The export's or the import's endpoint, under which the fields ask the server.
        url: string;
        // The resource's URL, or a relation manager's.
        resourceUrl: string;
        // The dialog reads the values from it, and gives it their errors.
        onStore: (store: FormStore) => void;
    } = $props();
    const store = useFormStore(() => ({ components, operation: 'create', live: { url: `${url}/form-state` } }));
    untrack(() => onStore(store));
</script>

<FormRenderer {store} {resourceUrl} optionsUrl={url} {optionLabels} columns={{}} />
