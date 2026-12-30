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
    type RecordView as View,
    type Resource,
    type ResourceRecord,
    modalWidth,
    focusFirstEmpty,
    hasWizard,
} from '@halogenhq/core';
import { recordHeading } from '@halogenhq/core/action-items';
import { RECORD_MODAL, recordModalUrl } from '@halogenhq/core/record-modal';
import type { Page } from '@inertiajs/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useImperativeHandle, useRef, useState, type ReactNode, type RefObject } from 'react';
import { DiscardDialog } from '@/components/actions/discard-dialog';
import { RecordViewBody } from '@/components/actions/record-view-body';
import { FormSkeleton } from '@/components/actions/form-skeleton';
import { FileProps } from '@/components/files/file-refresh';
import { FormRenderer } from '@/components/form/form-renderer';
import { SaveButtons } from '@/components/form/save-buttons';
import { MODAL_FOOTER, WizardActions } from '@/components/layouts/wizard-actions';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    DIALOG_BODY,
    PHONE_FOOTER,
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
import { usePanel } from '@/lib/panel-context';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyExport(() => import('@/components/form/conflict-dialog'), 'ConflictDialog');

type Props = {
    // The manager's or the simple resource's.
    resource: Resource;
    // The modal's records and its relationship selects' searches are under it.
    managerUrl: string;
    // None to create one.
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    // Of the record's files. A create has none.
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
    // `loading` shows the form's place until its record arrives, and `failed` closes the modal.
    status?: 'loading' | 'failed';
    // The related record as its View page shows it, in place of the form.
    view?: View;
    // Where the focus returns, or `null` for UI SDK's own return.
    finalFocus?: () => HTMLElement | null;
    // Runs once the modal's closing animation has ended.
    onClosed: () => void;
};

// The modal stays open with the fields' errors when the save fails, and a save that another overtook asks which values
// to keep, as the edit page does.
export function RelationManagerForm({ action, readOnly = false, view, finalFocus, onClosed, ...props }: Props) {
    const { resource, record, status } = props;
    // A form that failed to load keeps its skeleton as the modal closes.
    const loading = status !== undefined;
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const [busy, setBusy] = useState(false);
    const [asking, setAsking] = useState(false);
    const store = useRef<FormStore>(null);
    const alerts = !usePanel().withoutUnsavedChangesAlerts;
    // Each "Create and add another" starts the form over in the same modal.
    const [round, setRound] = useState(0);
    const showsEntries = view !== undefined || (readOnly && loading && resource.form.components.length === 0);
    const recordName = view ? recordTitle(view.resource, view.record) : record && recordTitle(resource, record);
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
    const heading = useRef<HTMLHeadingElement>(null);
    // The focus waits on the heading for the record, then goes to the first empty field. The buttons that waited leave
    // with the focus that one of them held.
    const waited = useRef(loading);
    useEffect(() => {
        if (loading || !waited.current) return;
        waited.current = false;
        const { activeElement } = document;
        if (activeElement !== heading.current && activeElement !== document.body) return;
        if (readOnly || !focusFirstEmpty(store.current)) heading.current?.focus();
    }, [loading, readOnly]);
    const root = {
        open: open && status !== 'failed',
        onOpenChange: change,
        onOpenChangeComplete: (next: boolean) => !next && onClosed(),
    };
    const form = (className: string, footer: (buttons: ReactNode) => ReactNode) => (
        <ManagerForm
            key={loading ? 'loading' : round}
            {...props}
            title={title}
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
    const body = (className: string, footer: (buttons: ReactNode) => ReactNode) =>
        showsEntries ? (
            <>
                <RecordViewBody view={view} heading={title} className={className} />
                {footer(
                    <Button type="button" variant="outline" onClick={() => change(false)}>
                        {t('relation_managers.close')}
                    </Button>,
                )}
            </>
        ) : (
            form(className, footer)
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
                <SheetContent
                    side={side}
                    className={cn(showsEntries && '@container', modalWidth(action.modalWidth, 'md'))}
                    initialFocus={loading ? () => heading.current : undefined}
                    finalFocus={finalFocus}
                >
                    <SheetHeader className="pe-12">
                        <SheetTitle ref={heading} tabIndex={-1} className="outline-none">
                            {title}
                        </SheetTitle>
                        {description && <SheetDescription>{description}</SheetDescription>}
                    </SheetHeader>
                    {body(SHEET_BODY, (buttons) => (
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
            <ResponsiveDialogContent
                className={cn(
                    showsEntries && '@container',
                    modalWidth(action?.modalWidth ?? resource.form.maxWidth, '2xl'),
                )}
                initialFocus={loading ? () => heading.current : undefined}
                finalFocus={finalFocus}
            >
                <DialogHeader className="pe-8">
                    <DialogTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                        {title}
                    </DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                {body(DIALOG_BODY, (buttons) => (
                    <DialogFooter className={PHONE_FOOTER}>{buttons}</DialogFooter>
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

type FormProps = Omit<Props, 'action' | 'view' | 'finalFocus' | 'onClosed'> & {
    title: string;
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
    status,
    title,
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
    const panel = usePanel();
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: recordUrl(managerUrl, resource, record) }
        : { method: 'post', url: managerUrl };
    // A manager's live fields send their state under its URL, as a simple resource's do under the resource's.
    const live: LiveEndpoint = record
        ? { url: `${managerUrl}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${managerUrl}/form-state`, action: 'create' };
    const loading = status !== undefined;
    const operation = readOnly ? 'view' : record ? 'edit' : 'create';
    const form = lockedForm ?? resource.form;
    // The modal opens on the content locale that its page shows, which the page's `?locale=` names.
    const store = useFormStore({
        components: form.components,
        operation,
        // The table's row isn't the form's record.
        record: loading ? undefined : record,
        // A locked record comes as its edit form's, whatever the modal shows of it.
        entryStatesOn: lockedForm ? 'edit' : operation,
        endpoint: readOnly ? undefined : endpoint,
        live: readOnly ? undefined : live,
        locales: form.locales,
        saveButtons: form.saveButtons,
        address: url,
    });
    const processing = useFormSelector(store, (form) => form.processing);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    const isDirty = useFormSelector(store, (form) => form.isDirty) && !readOnly;
    useImperativeHandle(storeRef, () => store, [store]);
    useUnsavedChanges(isDirty);
    useEffect(() => onBusy(processing), [processing, onBusy]);
    const another = !record && !readOnly && resource.table.createAnother === true;
    // The save button that sent the last save, or none for the form's own.
    const [pressed, setPressed] = useState<string>();
    const visit = (again = false) => ({
        only,
        preserveScroll: true,
        invalidateCacheTags: resourceCacheTag(resource.slug),
        onSuccess: (page: Page) => !failed(page) && onSaved(again),
    });
    const save = (again = false) => {
        setPressed(undefined);
        store.submit(endpoint.method, endpoint.url, visit(again));
    };

    const cancel = (
        <Button type="button" variant="outline" disabled={processing} onClick={onCancel}>
            {t(readOnly ? 'relation_managers.close' : 'actions.cancel')}
        </Button>
    );
    const submits = (label = submit) =>
        !readOnly && (
            <>
                {/* The form has one submit button, the last, for the Enter key presses the first. */}
                {another && (
                    <Button type="button" variant="outline" disabled={loading || processing} onClick={() => save(true)}>
                        {t('resources.form.create_another')}
                    </Button>
                )}
                <SaveButtons
                    store={store}
                    sent={processing ? pressed : undefined}
                    disabled={processing || loading}
                    onPress={(button) => {
                        setPressed(button.name);
                        store.saveWith(button, visit());
                    }}
                />
                <SubmitButton pending={processing && pressed === undefined} disabled={loading || processing}>
                    {label ?? t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
            </>
        );
    // A wizard draws the footer's buttons itself, in the modal's footer.
    const wizard = !readOnly && !loading && hasWizard(form.components);
    const [wizardFooter, setWizardFooter] = useState<HTMLDivElement | null>(null);
    const buttons = (
        <>
            {cancel}
            {submits()}
        </>
    );

    return (
        <form
            className="contents"
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (!readOnly && !loading) save();
            }}
        >
            <FieldGroup className={className} aria-busy={loading || undefined}>
                {loading ? (
                    <>
                        <span className="sr-only">{t('actions.modal.loading', { label: title })}</span>
                        <FormSkeleton components={form.components} operation={operation} columns={form.columns} />
                    </>
                ) : (
                    <WizardActions value={{ submit: submits, cancel, local: true, footer: wizardFooter }}>
                        <FileProps value={null}>
                            <FormRenderer
                                store={store}
                                resourceUrl={managerUrl}
                                optionLabels={optionLabels}
                                columns={form.columns}
                                recordKey={record ? recordKey(resource, record) : undefined}
                                files={{
                                    target: {
                                        resource: managerUrl.slice(panel.path.length + 1),
                                        record: record && recordKey(resource, record),
                                    },
                                    urls: fileUrls ?? {},
                                    downloadUrls,
                                    details: fileDetails,
                                }}
                            />
                        </FileProps>
                    </WizardActions>
                )}
            </FieldGroup>
            {footer(wizard ? <div ref={setWizardFooter} className={MODAL_FOOTER} /> : buttons)}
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
