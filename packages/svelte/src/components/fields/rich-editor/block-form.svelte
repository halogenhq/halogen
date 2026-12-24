<script lang="ts">
    import type { RichEditorBlockForm } from '@halogenhq/core';
    import { BlockInvalid, previewBlock, rememberBlockPreview } from '@halogenhq/core/rich-content';
    import type { BlockEdit } from '@halogenhq/core/rich-editor';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { Button } from '@/components/patterns/button';
    import { DIALOG_BODY } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogFooter } from '@/components/ui/dialog';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    let {
        form,
        url,
        resourceUrl,
        edit,
        onSaved,
        onCancel,
    }: {
        form: RichEditorBlockForm;
        url: string;
        resourceUrl: string;
        edit: BlockEdit;
        onSaved: (config: Record<string, unknown>) => void;
        onCancel: () => void;
    } = $props();
    const t = useTranslator();
    const store = useFormStore(() => ({
        components: form.form.components,
        operation: 'create' as const,
        record: edit.config,
    }));
    const failure = useFormSelector(store, (state): string | undefined => state.errors['']);
    let pending = $state(false);

    async function onsubmit(event: SubmitEvent) {
        event.preventDefault();
        pending = true;
        try {
            const { config, preview } = await previewBlock(url, edit.block.id, store.getSnapshot().submitted);
            const settled = config as Record<string, unknown>;
            rememberBlockPreview(url, edit.block.id, settled, preview);
            onSaved(settled);
        } catch (error) {
            store.setErrors(
                error instanceof BlockInvalid ? error.errors : { '': t('forms.fields.editor.block_failed') },
            );
        } finally {
            pending = false;
        }
    }
</script>

<form class="contents" novalidate {onsubmit}>
    <FieldGroup class={DIALOG_BODY}>
        <FormRenderer {store} {resourceUrl} />
        {#if failure.current}<p role="alert" class="text-sm text-destructive">{failure.current}</p>{/if}
    </FieldGroup>
    <DialogFooter>
        <Button type="button" variant="outline" disabled={pending} onclick={onCancel}>{t('actions.cancel')}</Button>
        <SubmitButton {pending}>{t('forms.fields.editor.apply')}</SubmitButton>
    </DialogFooter>
</form>
