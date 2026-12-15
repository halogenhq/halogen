import type { FormValues, RichEditorBlockForm } from '@halogenhq/core';
import { BlockInvalid, blockForm, previewBlock, rememberBlockPreview } from '@halogenhq/core/rich-content';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormStore } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import type { BlockEdit } from './custom-block';

type Props = {
    /** The editor's own routes, which serve the block's form and preview. */
    url: string;
    resourceUrl: string;
    edit: BlockEdit;
    /** Receives the block's config as the server validated it. */
    onSaved: (config: Record<string, unknown>) => void;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The modal of a custom block: its form, which it loads from the editor's routes, filled with the block's config when
 * it edits one. Applying sends the values to the server, which validates them with the form's rules and answers the
 * config and the preview, or the errors of the form's fields.
 */
export function BlockDialog({ url, resourceUrl, edit, onSaved, onClosed }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const [form, setForm] = useState<RichEditorBlockForm | null>(null);
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        const controller = new AbortController();
        blockForm(url, edit.block.id, controller.signal).then(
            setForm,
            () => !controller.signal.aborted && setFailed(true),
        );
        return () => controller.abort();
    }, [url, edit.block.id]);

    return (
        // A dialog renders in place, so the page's form would hold this one's form: the body holds it instead.
        <ResponsiveDialog
            container={document.body}
            open={open}
            onOpenChange={setOpen}
            onOpenChangeComplete={(next: boolean) => !next && onClosed()}
        >
            <ResponsiveDialogContent className={cn('@container', modalWidth(null, 'lg'))}>
                <DialogHeader className="pe-8">
                    <DialogTitle>{form?.heading ?? edit.block.label}</DialogTitle>
                </DialogHeader>
                {form ? (
                    <BlockForm
                        form={form}
                        url={url}
                        resourceUrl={resourceUrl}
                        edit={edit}
                        onSaved={(config) => {
                            onSaved(config);
                            setOpen(false);
                        }}
                        onCancel={() => setOpen(false)}
                    />
                ) : failed ? (
                    <p role="alert" className="text-sm text-destructive">
                        {t('forms.fields.editor.block_failed')}
                    </p>
                ) : (
                    <Skeleton className="h-24 w-full" />
                )}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

function BlockForm({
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
}) {
    const t = useTranslator();
    const store = useFormStore({ components: form.form.components, operation: 'create', record: edit.config });
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [pending, setPending] = useState(false);

    return (
        <form
            className="contents"
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                // React carries the submit through its own tree to the page's form, which holds this one only there.
                event.stopPropagation();
                setPending(true);
                previewBlock(url, edit.block.id, store.submitted as FormValues)
                    .then(({ config, preview }) => {
                        const settled = config as Record<string, unknown>;
                        rememberBlockPreview(url, edit.block.id, settled, preview);
                        onSaved(settled);
                    })
                    .catch((failure: unknown) =>
                        setErrors(
                            failure instanceof BlockInvalid
                                ? failure.errors
                                : { '': t('forms.fields.editor.block_failed') },
                        ),
                    )
                    .finally(() => setPending(false));
            }}
        >
            <FieldGroup className="min-h-0 flex-1 overflow-y-auto">
                <FormRenderer store={{ ...store, errors: { ...store.errors, ...errors } }} resourceUrl={resourceUrl} />
                {errors[''] && (
                    <p role="alert" className="text-sm text-destructive">
                        {errors['']}
                    </p>
                )}
            </FieldGroup>
            <DialogFooter>
                <Button
                    type="button"
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    disabled={pending}
                    onClick={onCancel}
                >
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={pending}>{t('forms.fields.editor.apply')}</SubmitButton>
            </DialogFooter>
        </form>
    );
}
