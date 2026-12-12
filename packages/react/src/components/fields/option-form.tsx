import type { OptionForm, SelectOption } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { FormRenderer } from '@/components/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

/** The error bag of an option form's save, which keeps its errors off the fields of the page's own form. */
const ERROR_BAG = 'optionForm';

type Props = {
    /** The option form's endpoint: the select's, or with the chosen record's key for an edit. */
    url: string;
    /** The modal's title until its form loads. */
    title: string;
    /** Receives the option of the record that the form saved. */
    onSaved: (option: SelectOption) => void;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The modal of a relationship select's option form: the related resource's form, which it loads from the select's
 * option-form endpoint, on a store of its own, with the labels of the record's choices and its files. Its file fields
 * upload for the related resource and the edited record. A save goes to the same endpoint, which writes the record
 * through the related resource, and comes back to the page with its errors alone, in an error bag of their own, or
 * with the saved record's option, flashed as `option`, which `onSaved` receives as the modal closes.
 */
export function OptionFormDialog({ url, title, onSaved, onClosed }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const [busy, setBusy] = useState(false);
    const [form, setForm] = useState<OptionForm | null>(null);
    const [failed, setFailed] = useState(false);

    useEffect(() => {
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({ method: 'get', url, headers: { Accept: 'application/json' }, signal: controller.signal })
            .then((response) => setForm(JSON.parse(response.data) as OptionForm))
            .catch(() => !controller.signal.aborted && setFailed(true));
        return () => controller.abort();
    }, [url]);

    return (
        // A dialog renders in place, so the page's form would hold this one's form: the body holds it instead.
        <ResponsiveDialog
            container={document.body}
            open={open}
            onOpenChange={(next: boolean) => !busy && setOpen(next)}
            onOpenChangeComplete={(next: boolean) => !next && onClosed()}
        >
            <ResponsiveDialogContent className={cn('@container', modalWidth(null, '2xl'))}>
                <DialogHeader className="pe-8">
                    <DialogTitle>{form?.heading ?? title}</DialogTitle>
                </DialogHeader>
                {form ? (
                    <OptionFormBody
                        form={form}
                        url={url}
                        onBusy={setBusy}
                        onSaved={(option) => {
                            onSaved(option);
                            setOpen(false);
                        }}
                        onCancel={() => setOpen(false)}
                    />
                ) : failed ? (
                    <p role="alert" className="text-sm text-destructive">
                        {t('forms.fields.select.option_form_failed')}
                    </p>
                ) : (
                    <Skeleton className="h-24 w-full" />
                )}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/** The option form and its buttons, on a store that starts from the record to edit, or blank for a create. */
function OptionFormBody({
    form,
    url,
    onBusy,
    onSaved,
    onCancel,
}: {
    form: OptionForm;
    url: string;
    onBusy: (busy: boolean) => void;
    onSaved: (option: SelectOption) => void;
    onCancel: () => void;
}) {
    const t = useTranslator();
    const record = form.record ?? undefined;
    const store = useFormStore(form.form.components, record ? 'edit' : 'create', record);
    useEffect(() => onBusy(store.processing), [store.processing]);

    return (
        <form
            className="contents"
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                // React carries the submit through its own tree to the page's form, which holds this one only there.
                event.stopPropagation();
                store.submit(record ? 'patch' : 'post', url, {
                    // The page reloads nothing but the errors, and keeps its own form as the user left it.
                    only: ['errors'],
                    errorBag: ERROR_BAG,
                    preserveState: true,
                    preserveScroll: true,
                    onFlash: (flash) => flash.option && onSaved(flash.option),
                });
            }}
        >
            <FieldGroup className="min-h-0 flex-1 overflow-y-auto">
                <FormRenderer
                    store={store}
                    resourceUrl={form.resourceUrl}
                    optionLabels={form.optionLabels}
                    columns={form.form.columns}
                    recordKey={form.recordKey ?? undefined}
                    files={{
                        target: { resource: form.resource, record: form.recordKey ?? undefined },
                        urls: form.fileUrls,
                    }}
                />
            </FieldGroup>
            <DialogFooter>
                <Button type="button" variant="outline" disabled={store.processing} onClick={onCancel}>
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={store.processing}>
                    {t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
            </DialogFooter>
        </form>
    );
}
