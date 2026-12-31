<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const FileUploadField = lazyPart(chunks.FileUpload, 'FileUploadField');
</script>

<script lang="ts">
    import type { FieldComponent, FieldProps } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { FormContext } from './context';

    let {
        component,
        path,
        context,
        ...control
    }: FieldProps<Extract<FieldComponent, { component: 'FileUpload' }>> & {
        path: string;
        context: FormContext;
    } = $props();
    const names = useFormSelector(
        untrack(() => context.store),
        (form) => (component.fileNamesField ? form.values[component.fileNamesField] : undefined),
    );
    const uploads = useFormSelector(
        untrack(() => context.store),
        (form) => form.uploads[component.name],
    );
</script>

<FileUploadField
    {...control}
    {component}
    target={context.files?.target}
    {path}
    urls={context.files?.urls?.[path]}
    downloadUrls={context.files?.downloadUrls?.[path]}
    details={context.files?.details?.[path]}
    names={names.current}
    person={context.files?.person}
    store={context.store}
    uploads={uploads.current}
/>
