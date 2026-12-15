import {
    failed,
    recordKey,
    recordTitle,
    recordUrl,
    resourceCacheTag,
    type Action,
    type FileUrls,
    type Form,
    type FormEndpoint,
    type LiveEndpoint,
    type OptionLabels,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { useEffect, useState, type ReactNode } from 'react';
import { ConflictDialog } from '@/components/form/conflict-dialog';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { FieldGroup } from '@/components/ui/field';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { useFormStore } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

/** The name of the submit button that saves the record and starts the form over for the next. */
const ANOTHER = 'another';

type Props = {
    /** The manager's or the simple resource's schema, whose form the modal shows. */
    resource: Resource;
    /** The URL under which the modal creates and updates records and its relationship selects search. */
    managerUrl: string;
    /** The record to edit or view, with its version, or none to create one. */
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    /** The URLs of the files that the record's file fields hold, which a simple resource's form uploads. */
    fileUrls?: FileUrls;
    /** The page props of the table, which a save reloads alone. */
    only: string[];
    /** The action that opened the modal, Create or a row's Edit or View, whose slide-over and width it takes. */
    action?: Action;
    /** Whether the modal shows the record without saving it, as `ViewAction` opens it. */
    readOnly?: boolean;
    /**
     * The form of a record that the manager's `form_locked` locks: every field read-only, under the reason, which the
     * edit modal shows in place of the manager's form, without saving.
     */
    lockedForm?: Form;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * A relation manager's or a simple resource's create, edit or View modal: its form on a store of its own, in a dialog
 * or, when its action slides over, in a sheet at the side of the page. A save goes to the manager or the resource and
 * comes back to the page with the table alone. The modal stays open with the fields' errors when the save fails, and a save that another
 * overtook asks which values to keep, as the edit page does. A create offers "Create & create another" unless the
 * manager's table turns it off, which starts the form over, blank, once the record is saved. The View modal shows the
 * form read-only, and so does the edit modal of a locked record, with the reason above its fields.
 */
export function RelationManagerForm({ action, readOnly = false, onClosed, ...props }: Props) {
    const { resource, record } = props;
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const [busy, setBusy] = useState(false);
    // Each "Create & create another" starts the form over in the same modal.
    const [round, setRound] = useState(0);
    const title = !record
        ? t('resources.pages.create.title', { label: resource.modelLabel })
        : t(readOnly ? 'resources.pages.view.title' : 'resources.pages.edit.title', {
              title: recordTitle(resource, record),
          });
    const root = {
        open,
        onOpenChange: (next: boolean) => !busy && setOpen(next),
        onOpenChangeComplete: (next: boolean) => !next && onClosed(),
    };
    const form = (footer: (buttons: ReactNode) => ReactNode, className?: string) => (
        <ManagerForm
            key={round}
            {...props}
            readOnly={readOnly || props.lockedForm !== undefined}
            className={className}
            footer={footer}
            onBusy={setBusy}
            onSaved={(another) => (another ? setRound((round) => round + 1) : setOpen(false))}
            onCancel={() => setOpen(false)}
        />
    );

    if (action?.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = (action.slideOverPosition === 'start') !== rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent side={side} className={modalWidth(action.modalWidth, 'md')}>
                    <SheetHeader className="pe-12">
                        <SheetTitle>{title}</SheetTitle>
                    </SheetHeader>
                    {form(
                        (buttons) => (
                            <SheetFooter className="flex-row justify-end">{buttons}</SheetFooter>
                        ),
                        'px-4',
                    )}
                </SheetContent>
            </Sheet>
        );
    }
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent className={modalWidth(action?.modalWidth, '2xl')}>
                <DialogHeader className="pe-8">
                    <DialogTitle>{title}</DialogTitle>
                </DialogHeader>
                {form((buttons) => (
                    <DialogFooter>{buttons}</DialogFooter>
                ))}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

type FormProps = Omit<Props, 'action' | 'onClosed'> & {
    readOnly: boolean;
    /** The classes of the fields' area. */
    className?: string;
    /** The modal's footer around the form's buttons. */
    footer: (buttons: ReactNode) => ReactNode;
    /** Tells the modal whether a save runs, which keeps it open meanwhile. */
    onBusy: (busy: boolean) => void;
    /** Runs once the record is saved, with whether the user asked to create another. */
    onSaved: (another: boolean) => void;
    onCancel: () => void;
};

/** The modal's form and its buttons, on a store that starts from the record, or blank for a create. */
function ManagerForm({
    resource,
    managerUrl,
    record,
    optionLabels,
    fileUrls,
    only,
    readOnly,
    lockedForm,
    className,
    footer,
    onBusy,
    onSaved,
    onCancel,
}: FormProps) {
    const t = useTranslator();
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: recordUrl(managerUrl, resource, record) }
        : { method: 'post', url: managerUrl };
    // A manager's live fields send their state under its URL, as a simple resource's do under the resource's.
    const live: LiveEndpoint = record
        ? { url: `${managerUrl}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${managerUrl}/form-state`, action: 'create' };
    const operation = readOnly ? 'view' : record ? 'edit' : 'create';
    const form = lockedForm ?? resource.form;
    const store = useFormStore({
        components: form.components,
        operation,
        record,
        endpoint: readOnly ? undefined : endpoint,
        live: readOnly ? undefined : live,
    });
    useEffect(() => onBusy(store.processing), [store.processing]);
    const another = !record && !readOnly && resource.table.createAnother === true;

    const buttons = readOnly ? (
        <Button type="button" variant="outline" className={cn('h-control', controlSurface)} onClick={onCancel}>
            {t('relation_managers.close')}
        </Button>
    ) : (
        <>
            <Button
                type="button"
                variant="outline"
                className={cn('h-control', controlSurface)}
                disabled={store.processing}
                onClick={onCancel}
            >
                {t('actions.cancel')}
            </Button>
            {another && (
                <Button
                    type="submit"
                    name={ANOTHER}
                    variant="outline"
                    className={cn('h-control', controlSurface)}
                    disabled={store.processing}
                >
                    {t('resources.form.create_another')}
                </Button>
            )}
            <SubmitButton pending={store.processing}>
                {t(record ? 'resources.form.save' : 'resources.form.create')}
            </SubmitButton>
        </>
    );

    return (
        <form
            className="contents"
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (readOnly) return;
                const submitter = (event.nativeEvent as SubmitEvent).submitter;
                const again = submitter?.getAttribute('name') === ANOTHER;
                store.submit(endpoint.method, endpoint.url, {
                    only,
                    preserveScroll: true,
                    invalidateCacheTags: resourceCacheTag(resource.slug),
                    onSuccess: (page) => !failed(page) && onSaved(again),
                });
            }}
        >
            <FieldGroup className={cn('min-h-0 flex-1 overflow-y-auto', className)}>
                <FormRenderer
                    store={store}
                    resourceUrl={managerUrl}
                    optionLabels={optionLabels}
                    columns={form.columns}
                    recordKey={record ? recordKey(resource, record) : undefined}
                    files={
                        fileUrls && {
                            target: { resource: resource.slug, record: record && recordKey(resource, record) },
                            urls: fileUrls,
                        }
                    }
                />
            </FieldGroup>
            {footer(buttons)}
            {store.conflicts.length > 0 && (
                <ConflictDialog
                    conflicts={store.conflicts}
                    onResolve={store.resolveConflicts}
                    onDismiss={store.dismissConflicts}
                />
            )}
        </form>
    );
}
