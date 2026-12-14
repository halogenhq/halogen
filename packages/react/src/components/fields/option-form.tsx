import { shownFields, type OptionForm, type SelectOption } from '@halogenhq/core';
import { http } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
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

// Keeps the option form's errors off the fields of the page's own form.
const ERROR_BAG = 'optionForm';

type Props = {
    // The select's endpoint, with the chosen record's key for an edit.
    url: string;
    // The modal's title until its form loads.
    title: string;
    // What a create starts with, of the fields the form has, such as the name the user searched for.
    draft?: Record<string, string>;
    onSaved: (option: SelectOption) => void;
    // Runs once the modal's closing animation has ended.
    onClosed: () => void;
};

// The related resource's form, loaded from the select's option-form endpoint, on a store of its own. A save writes the
// record through the related resource and comes back with its errors in their own bag, or with the saved record's
// option flashed as `option`, which `onSaved` receives as the modal closes.
export function OptionFormDialog({ url, title, draft, onSaved, onClosed }: Props) {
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
                        draft={draft}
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

// The form and its buttons, on a store that starts from the record to edit, or from `draft` for a create.
function OptionFormBody({
    form,
    url,
    draft,
    onBusy,
    onSaved,
    onCancel,
}: {
    form: OptionForm;
    url: string;
    draft?: Record<string, string>;
    onBusy: (busy: boolean) => void;
    onSaved: (option: SelectOption) => void;
    onCancel: () => void;
}) {
    const t = useTranslator();
    const record = form.record ?? undefined;
    const operation = record ? 'edit' : 'create';
    const [filled] = useState(() => {
        if (record || !draft) return undefined;
        const names = new Set(shownFields(form.form.components, operation).map((field) => field.name));
        const kept = Object.entries(draft).filter(([name]) => names.has(name));
        return kept.length > 0 ? Object.fromEntries(kept) : undefined;
    });
    const store = useFormStore(form.form.components, operation, record, undefined, undefined, undefined, filled);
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
                <Button
                    type="button"
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    disabled={store.processing}
                    onClick={onCancel}
                >
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={store.processing}>
                    {t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
            </DialogFooter>
        </form>
    );
}
