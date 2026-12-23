import {
    failed,
    recordKey,
    recordTitle,
    recordUrl,
    resourceCacheTag,
    type Action,
    type FileDetailsByPath,
    type FileUrls,
    type Form,
    type FormStore,
    type FormEndpoint,
    type LiveEndpoint,
    type OptionLabels,
    type RecordModal as Modal,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { RECORD_MODAL, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useImperativeHandle, useRef, useState, type ReactNode, type RefObject } from 'react';
import { DiscardDialog } from '@/components/actions/discard-dialog';
import { recordHeading } from '@/components/actions/builtin-actions';
import { controlSurface } from '@/components/fields/control-state';
import { FileProps } from '@/components/files/file-refresh';
import { FormRenderer } from '@/components/form/form-renderer';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    DIALOG_BODY,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { FieldGroup } from '@/components/ui/field';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { modalWidth } from '@/lib/modal-width';
import { usePanel } from '@/lib/panel-context';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyExport(() => import('@/components/form/conflict-dialog'), 'ConflictDialog');

// The submit button that saves the record and starts the form over for the next.
const ANOTHER = 'another';

type Props = {
    // The manager's or the simple resource's.
    resource: Resource;
    // The modal's records and its relationship selects' searches are under it.
    managerUrl: string;
    // None to create one.
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    // A simple resource's form uploads files.
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // The table's, which a save reloads alone.
    only: string[];
    // Create or a row's Edit or View, whose slide-over and width the modal takes.
    action?: Action;
    readOnly?: boolean;
    // The edit modal of a locked record shows it in place of the manager's form: every field read-only, under the
    // reason.
    lockedForm?: Form;
    // Runs once the modal's closing animation has ended.
    onClosed: () => void;
};

// The modal stays open with the fields' errors when the save fails, and a save that another overtook asks which values
// to keep, as the edit page does.
export function RelationManagerForm({ action, readOnly = false, onClosed, ...props }: Props) {
    const { resource, record } = props;
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const [busy, setBusy] = useState(false);
    const [asking, setAsking] = useState(false);
    const store = useRef<FormStore>(null);
    const alerts = !usePanel().withoutUnsavedChangesAlerts;
    // Each "Create & create another" starts the form over in the same modal.
    const [round, setRound] = useState(0);
    const recordName = record && recordTitle(resource, record);
    const title =
        (action && recordHeading(action, t, recordName, resource.modelLabel)) ??
        (recordName === undefined
            ? t('resources.pages.create.title', { label: resource.modelLabel })
            : t(readOnly ? 'resources.pages.view.title' : 'resources.pages.edit.title', { title: recordName }));
    const description = action?.modalDescription;
    const change = (next: boolean) => {
        if (busy) return;
        if (!next && alerts && store.current?.getSnapshot().isDirty) setAsking(true);
        else setOpen(next);
    };
    const root = {
        open,
        onOpenChange: change,
        onOpenChangeComplete: (next: boolean) => !next && onClosed(),
    };
    const form = (className: string, footer: (buttons: ReactNode) => ReactNode) => (
        <ManagerForm
            key={round}
            {...props}
            readOnly={readOnly || props.lockedForm !== undefined}
            className={className}
            footer={footer}
            onBusy={setBusy}
            onSaved={(another) => (another ? setRound((round) => round + 1) : setOpen(false))}
            onCancel={() => change(false)}
            submit={action?.modalSubmitActionLabel}
            storeRef={store}
        />
    );
    const discard = (
        <DiscardDialog
            open={asking}
            onKeep={() => setAsking(false)}
            onDiscard={() => {
                setAsking(false);
                setOpen(false);
            }}
        />
    );

    if (action?.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent side={side} className={modalWidth(action.modalWidth, 'md')}>
                    <SheetHeader className="pe-12">
                        <SheetTitle>{title}</SheetTitle>
                        {description && <SheetDescription>{description}</SheetDescription>}
                    </SheetHeader>
                    {form(SHEET_BODY, (buttons) => (
                        <SheetFooter className="flex-col-reverse sm:flex-row sm:flex-wrap sm:justify-end">
                            {buttons}
                        </SheetFooter>
                    ))}
                    {discard}
                </SheetContent>
            </Sheet>
        );
    }
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent className={modalWidth(action?.modalWidth, '2xl')}>
                <DialogHeader className="pe-8">
                    <DialogTitle>{title}</DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                {form(DIALOG_BODY, (buttons) => (
                    <DialogFooter>{buttons}</DialogFooter>
                ))}
                {discard}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

type RecordModalProps = Pick<Props, 'resource' | 'action' | 'only'> & {
    // The list's `recordModal` prop.
    modal: Modal;
};

// The modal under the simple resource's own URL, which the list's URL opens (`recordModalUrl`). It closes on the
// client, dropping the modal from the list's URL and its prop.
export function RecordModal({ resource, modal, action, only }: RecordModalProps) {
    const { props, url } = usePage();
    return (
        <RelationManagerForm
            key={modal.record ? recordKey(resource, modal.record) : ''}
            resource={resource}
            managerUrl={`${props.panel.path}/${resource.slug}`}
            record={modal.record ?? undefined}
            optionLabels={modal.optionLabels}
            fileUrls={modal.fileUrls}
            downloadUrls={modal.downloadUrls}
            fileDetails={modal.fileDetails}
            lockedForm={modal.lockedForm ?? undefined}
            only={only}
            action={action}
            onClosed={() =>
                router.replace({
                    url: recordModalUrl(url),
                    preserveState: true,
                    preserveScroll: true,
                    props: (current) => ({ ...current, [RECORD_MODAL]: null }),
                })
            }
        />
    );
}

type FormProps = Omit<Props, 'action' | 'onClosed'> & {
    readOnly: boolean;
    className: string;
    footer: (buttons: ReactNode) => ReactNode;
    // The modal stays open while a save runs.
    onBusy: (busy: boolean) => void;
    // `another` says that the user asked to create another.
    onSaved: (another: boolean) => void;
    onCancel: () => void;
    // In place of the save's or the create's.
    submit?: string;
    storeRef: RefObject<FormStore | null>;
};

function ManagerForm({
    resource,
    managerUrl,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    only,
    readOnly,
    lockedForm,
    className,
    footer,
    onBusy,
    onSaved,
    onCancel,
    submit,
    storeRef,
}: FormProps) {
    const t = useTranslator();
    const { url } = usePage();
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: recordUrl(managerUrl, resource, record) }
        : { method: 'post', url: managerUrl };
    // A manager's live fields send their state under its URL, as a simple resource's do under the resource's.
    const live: LiveEndpoint = record
        ? { url: `${managerUrl}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${managerUrl}/form-state`, action: 'create' };
    const operation = readOnly ? 'view' : record ? 'edit' : 'create';
    const form = lockedForm ?? resource.form;
    // The modal opens on the content locale that its page shows, which the page's `?locale=` names.
    const store = useFormStore({
        components: form.components,
        operation,
        record,
        endpoint: readOnly ? undefined : endpoint,
        live: readOnly ? undefined : live,
        locales: form.locales,
        address: url,
    });
    const processing = useFormSelector(store, (form) => form.processing);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    const isDirty = useFormSelector(store, (form) => form.isDirty) && !readOnly;
    useImperativeHandle(storeRef, () => store, [store]);
    useUnsavedChanges(isDirty);
    useEffect(() => onBusy(processing), [processing, onBusy]);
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
                disabled={processing}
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
                    disabled={processing}
                >
                    {t('resources.form.create_another')}
                </Button>
            )}
            <SubmitButton pending={processing}>
                {submit ?? t(record ? 'resources.form.save' : 'resources.form.create')}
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
            <FieldGroup className={className}>
                <FileProps value={null}>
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
                                downloadUrls,
                                details: fileDetails,
                            }
                        }
                    />
                </FileProps>
            </FieldGroup>
            {footer(buttons)}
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
