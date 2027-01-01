import { shownFields, type OptionForm, type SelectOption, modalWidth } from '@halogenhq/core';
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { FileProps } from '@/components/files/file-refresh';
import { FormRenderer } from '@/components/form/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyExport(() => import('@/components/form/conflict-dialog'), 'ConflictDialog');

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
    const { data: form, error } = useJson<OptionForm>(url);
    const failed = error !== undefined;
    const heading = useRef<HTMLHeadingElement>(null);

    return (
        // A dialog renders in place, so the page's form would hold this one's form: the body holds it instead.
        <ResponsiveDialog
            container={document.body}
            open={open}
            onOpenChange={(next: boolean) => !busy && setOpen(next)}
            onOpenChangeComplete={(next: boolean) => !next && onClosed()}
        >
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(null, '2xl'))}
                initialFocus={() => heading.current}
            >
                <DialogHeader className="pe-8">
                    <DialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {form?.heading ?? title}
                    </DialogTitle>
                </DialogHeader>
                {form ? (
                    <OptionFormBody
                        form={form}
                        url={url}
                        draft={draft}
                        focusesField={() => document.activeElement === heading.current}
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
    focusesField,
    onBusy,
    onSaved,
    onCancel,
}: {
    form: OptionForm;
    url: string;
    draft?: Record<string, string>;
    // Whether the focus still waits on the heading for the form.
    focusesField: () => boolean;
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
    const store = useFormStore({
        components: form.form.components,
        operation,
        record,
        entryStatesOn: operation,
        draft: filled,
    });
    const processing = useFormSelector(store, (form) => form.processing);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    useEffect(() => onBusy(processing), [processing, onBusy]);
    const element = useRef<HTMLFormElement>(null);
    const focusField = useEffectEvent(() => {
        // On a touch screen the keyboard would cover the form before it is read.
        if (!focusesField() || window.matchMedia('(pointer: coarse)').matches) return;
        const { fields, values } = store.getSnapshot();
        const isEmpty = (value: unknown) => value == null || value === '' || (Array.isArray(value) && !value.length);
        const empty = record ? [] : fields.filter(({ name }) => isEmpty(values[name]));
        for (const { name } of [...empty, ...fields]) {
            const control = element.current?.querySelector<HTMLElement>(`#${CSS.escape(name)}`);
            control?.focus();
            if (control && document.activeElement === control) return;
        }
    });
    useEffect(() => focusField(), []);

    return (
        <form
            ref={element}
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
            <FieldGroup className={DIALOG_BODY}>
                <FileProps value={null}>
                    <FormRenderer
                        store={store}
                        resourceUrl={form.resourceUrl}
                        optionLabels={form.optionLabels}
                        columns={form.form.columns}
                        recordKey={form.recordKey ?? undefined}
                        files={{
                            target: { resource: form.resource, record: form.recordKey ?? undefined },
                            urls: form.fileUrls,
                            downloadUrls: form.downloadUrls,
                            details: form.fileDetails,
                        }}
                    />
                </FileProps>
            </FieldGroup>
            <DialogFooter>
                <Button type="button" variant="outline" disabled={processing} onClick={onCancel}>
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={processing}>
                    {t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
            </DialogFooter>
            {conflicts.length > 0 && (
                <Suspense>
                    <ConflictDialog
                        conflicts={conflicts}
                        onResolve={store.resolveConflicts}
                        onDismiss={store.dismissConflicts}
                    />
                </Suspense>
            )}
        </form>
    );
}
