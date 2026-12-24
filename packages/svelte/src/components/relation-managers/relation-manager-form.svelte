<script lang="ts">
    import { recordKey, type Action, type RecordModal, type Resource } from '@halogenhq/core';
    import { RECORD_MODAL, recordModalUrl } from '@halogenhq/core/record-modal';
    import { router, usePage } from '@inertiajs/svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import FormModal from './relation-manager-form/form-modal.svelte';

    // The modal under the simple resource's own URL, which the list's URL opens (`recordModalUrl`). It closes on the
    // client, dropping the modal from the list's URL and its prop.
    let {
        resource,
        modal,
        action,
        only,
    }: {
        resource: Resource;
        // The list's `recordModal` prop.
        modal: RecordModal;
        action?: Action;
        only: string[];
    } = $props();

    const page = usePage();
    const panel = usePanel();
    const close = () =>
        router.replace({
            url: recordModalUrl(page.url),
            preserveState: true,
            preserveScroll: true,
            props: (current) => ({ ...current, [RECORD_MODAL]: null }),
        });
</script>

<FormModal
    {resource}
    managerUrl={`${panel.current.path}/${resource.slug}`}
    record={modal.record ?? undefined}
    optionLabels={modal.optionLabels}
    fileUrls={modal.fileUrls}
    downloadUrls={modal.downloadUrls}
    fileDetails={modal.fileDetails}
    lockedForm={modal.lockedForm ?? undefined}
    {only}
    {action}
    onClosed={close}
/>
