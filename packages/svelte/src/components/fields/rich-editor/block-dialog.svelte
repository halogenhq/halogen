<script lang="ts">
    import { modalWidth, type RichEditorBlockForm } from '@halogenhq/core';
    import { blockForm } from '@halogenhq/core/rich-content';
    import type { BlockEdit } from '@halogenhq/core/rich-editor';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Skeleton } from '@/components/ui/skeleton';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import BlockForm from './block-form.svelte';

    // The server validates the values with the form's rules, and answers the config and the preview, or the errors of the
    // form's fields.
    let {
        url,
        resourceUrl,
        edit,
        onSaved,
        onClosed,
    }: {
        // They serve the block's form and preview.
        url: string;
        resourceUrl: string;
        edit: BlockEdit;
        // Takes the config as the server validated it.
        onSaved: (config: Record<string, unknown>) => void;
        // Once the modal's closing animation has ended.
        onClosed: () => void;
    } = $props();
    const t = useTranslator();
    let open = $state(true);
    let form = $state.raw<RichEditorBlockForm>();
    let failed = $state(false);

    $effect(() => {
        const controller = new AbortController();
        blockForm(url, edit.block.id, controller.signal).then(
            (loaded) => (form = loaded),
            () => controller.signal.aborted || (failed = true),
        );
        return () => controller.abort();
    });

    function saved(config: Record<string, unknown>) {
        onSaved(config);
        open = false;
    }
</script>

<!-- A dialog renders in place, so the page's form would hold this one's form: the body holds it instead. -->
<ResponsiveDialog bind:open container={body} onOpenChangeComplete={(next) => next || onClosed()}>
    <ResponsiveDialogContent class={cn('@container', modalWidth(null, 'lg'))}>
        <DialogHeader class="pe-8">
            <DialogTitle>{form?.heading ?? edit.block.label}</DialogTitle>
        </DialogHeader>
        {#if form}
            <BlockForm {form} {url} {resourceUrl} {edit} onSaved={saved} onCancel={() => (open = false)} />
        {:else if failed}
            <p role="alert" class="text-sm text-destructive">{t('forms.fields.editor.block_failed')}</p>
        {:else}
            <Skeleton class="h-24 w-full" />
        {/if}
    </ResponsiveDialogContent>
</ResponsiveDialog>
