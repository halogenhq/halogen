<script module lang="ts">
    import { chunks } from '@/components/actions/action-chunks';
    import { lazyPart } from '@/lib/lazy';

    const ConfirmationModal = lazyPart(chunks.confirmation, 'ConfirmationModal');
    const FormModal = lazyPart(chunks.form, 'FormModal');
</script>

<script lang="ts">
    import { hasForm } from '@halogenhq/core/action-run';
    import { router } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useActionModal } from '@/lib/use-action-modal.svelte';
    import type { ActionModalProps } from './context';

    // A modal that depends on its record, or that a deep link opens, reads its record from the `action-modal` endpoint,
    // which the server authorizes as the run. The read starts as the modal opens, beside the modal's code rather than
    // after it.
    let { open = $bindable(), ...props }: ActionModalProps = $props();
    const loaded = useActionModal(() => ({
        loads: props.action.recordModal === true || props.options.authorize === true,
        resourceUrl: props.resourceUrl,
        action: props.name,
        key: props.options.key,
        open,
        parentInput: props.parentInput,
        onFailed: () => (open = false),
        onInvalid: props.onInvalid,
    }));
    const Modal = $derived(hasForm(props.action) ? FormModal : ConfirmationModal);

    // A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
    $effect(() => {
        if (!open) return;
        return router.on('location', ({ detail }) => {
            if (detail.versionChange) return;
            open = false;
            props.options.onSuccess?.();
        });
    });
</script>

<Suspense>
    <Modal
        {...props}
        loaded={loaded.current}
        bind:open={() => open && !(props.options.authorize && loaded.current.loading), (next) => (open = next)}
    />
</Suspense>
