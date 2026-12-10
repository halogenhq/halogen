import {
    colorClass,
    describeError,
    failed,
    resourceCacheTag,
    shownFields,
    type Action,
    type ActionModal as RecordModal,
    type Alignment,
    type Component,
    type FormStoreValues,
    type Notification,
    type OptionLabels,
    type Translator,
} from '@halogenhq/core';
import { actionUploadTarget } from '@halogenhq/core/upload';
import { HttpResponseError, type Page } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { LoaderCircleIcon, TriangleExclamationPointIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import { body, runOptimistic, runUrl, type RunOptions } from '@/components/actions/action-runner';
import { ActionIcon, actionLabel } from '@/components/actions/builtin-actions';
import { FormRenderer } from '@/components/form-renderer';
import { Icon } from '@/components/icon';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { hasWizard } from '@/components/resource-form';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogMedia,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { PendingLabel, SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldGroup } from '@/components/ui/field';
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import { toast } from '@/lib/toast';

/**
 * The classes of the modal's `modalAlignment`, for its header and for its buttons. Without one, a small modal is
 * centered, and any other keeps its header at the start and its buttons at the end.
 */
const ALIGNMENTS: Record<Alignment, { header: string; footer: string }> = {
    start: { header: 'items-start text-start', footer: 'justify-start' },
    center: { header: 'items-center text-center', footer: 'justify-center' },
    end: { header: 'items-end text-end', footer: 'justify-end' },
};
const UNALIGNED = { header: '', footer: 'justify-end' };

export type ActionModalProps = {
    action: Action;
    /** The endpoint that runs the action. */
    url: string;
    /** The resource's URL, under which the modal's relationship selects search their options. */
    resourceUrl: string;
    /** The resource's slug, whose cached pages a run invalidates. */
    slug: string;
    /**
     * Who owns the action, the resource `slug` or the schema page `slug`, for whose action the modal's file fields
     * upload (see `actionUploadTarget`). Without it, they upload nothing.
     */
    uploads?: 'resource' | 'page';
    /** A bulk action's selection, the page's wording of the modal, and what follows a run. */
    options: RunOptions;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /**
     * Where the focus returns when the modal closes: the trigger, or the menu's when a menu item opened it, or `null`
     * for UI SDK's own return when neither is left.
     */
    finalFocus: () => HTMLElement | null;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
    /** A footer action's: the validated input of the modal that it opened from, which its own modal's fill reads. */
    parentInput?: FormStoreValues;
};

/** What the modal shows of its record, once the page has sent it, for an action whose modal depends on the record. */
type Loaded = { loading: boolean; modal?: RecordModal };

type ModalProps = ActionModalProps & { loaded: Loaded };

/**
 * The modal that an action opens before it runs: a confirmation, or a form of its content, its fields and its footer
 * actions, in a dialog or, with `slideOver`, in a sheet at the side of the page. While the action runs, the modal waits
 * with its button spinning. It closes once the action has run, and stays open when it fails: with the fields' errors,
 * or with the danger toast of an error the action halted with, so that the user may try again.
 *
 * A modal that depends on its record (`hasRecordModal`), with a `fill`, a heading, a description or content of its
 * own, asks the page for them as the partial reload of its `actionModal` prop, which the server authorizes as the
 * run. A refusal shows as a danger toast, and the modal closes. A modal that a deep link opens (`authorize`) asks the
 * same of any action, and shows only once the page has sent it.
 */
export function ActionModal(props: ActionModalProps) {
    const { action, url, open, options, parentInput, onOpenChange } = props;
    const loads = action.hasRecordModal === true || options.authorize === true;
    const loaded = useRecordModal(loads, url, options.modalFrom, open, parentInput, () => onOpenChange(false));
    // A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
    useEffect(() => (open ? router.on('location', () => succeeded(props)) : undefined), [open]);
    const shown = { ...props, open: open && !(options.authorize && loaded.loading), loaded };
    const form = Boolean(action.schema?.length || action.modalContent || action.extraFooterActions?.length);
    return form ? <FormModal {...shown} /> : <ConfirmationModal {...shown} />;
}

/**
 * The record's modal of the action whose endpoint `url` names the record and the action, when the modal `loads` it, as a
 * partial reload of the page: the list, or the record's edit or View page, each time the modal opens, as the record may
 * have changed since, or the edit page for a row of one of its relation managers. On a page that serves no modal, such
 * as a dashboard with a table widget, the resource's list at `modalFrom` serves it. A footer action's sends its parent's
 * input along.
 */
function useRecordModal(
    loads: boolean,
    url: string,
    modalFrom: string | undefined,
    open: boolean,
    parentInput: FormStoreValues | undefined,
    onFailed: () => void,
): Loaded {
    const page = usePage();
    const t = useTranslator();
    const [loaded, setLoaded] = useState<Loaded>({ loading: loads });

    useEffect(() => {
        if (!loads || !open) return;
        setLoaded({ loading: true });
        const path = new URL(url, window.location.href).pathname;
        const [, key, name] = /\/([^/]+)\/actions\/([^/]+)$/.exec(path) ?? [];
        if (!key || !name) return;
        const query = new URLSearchParams({ action: decodeURIComponent(name), record: decodeURIComponent(key) });
        // A relation manager's row action names its manager, whose record the page then finds.
        const [, relation] = /\/relations\/([^/]+)\/[^/]+\/actions\/[^/]+$/.exec(path) ?? [];
        if (relation) query.set('relation', decodeURIComponent(relation));
        if (parentInput) query.set('input', JSON.stringify(parentInput));
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'get',
                url: `${new URL(modalFrom ?? page.url, window.location.href).pathname}?${query}`,
                headers: {
                    'X-Inertia': 'true',
                    ...(page.version ? { 'X-Inertia-Version': page.version } : {}),
                    'X-Inertia-Partial-Component': modalFrom ? 'Halogen/Resources/Index' : page.component,
                    'X-Inertia-Partial-Data': 'actionModal',
                },
                signal: controller.signal,
            })
            .then((response) => {
                // A page without the modal, such as the one that invalid parent input goes back to, failed.
                const { actionModal } = (JSON.parse(response.data) as Page<{ actionModal?: RecordModal }>).props;
                if (!actionModal) throw new Error('The page sent no modal.');
                setLoaded({ loading: false, modal: actionModal });
            })
            .catch((failure: unknown) => {
                if (controller.signal.aborted) return;
                void toast(refusal(t, failure));
                onFailed();
            });
        return () => controller.abort();
    }, [url, open]);

    return loaded;
}

/** The danger toast of a modal that the page didn't send: the policy's message of a `403`, or its status's. */
function refusal(t: Translator, failure: unknown): Notification {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    let message: string | undefined;
    if (failure instanceof HttpResponseError) {
        try {
            const page = JSON.parse(failure.response.data) as Page<{ error?: { message?: string } }>;
            message = page.props.error?.message;
        } catch {
            message = undefined;
        }
    }
    const { title, description } = describeError(t, status);
    return { status: 'danger', title, body: status === 403 && message ? message : description };
}

/**
 * The modal of an action that only asks to confirm. Without a description of its own it asks whether to go on, as
 * Filament's does, so that the alert dialog always has the message it points at. Its button says what the action does,
 * filled with the action's color, solid red for a danger action. The focus starts on the button, or on the heading for
 * a danger action, so that Enter never deletes what the user hasn't read about yet.
 */
function ConfirmationModal(props: ModalProps) {
    const { action, url, slug, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const [processing, setProcessing] = useState(false);
    const heading = useRef<HTMLHeadingElement>(null);
    const submit = useRef<HTMLButtonElement>(null);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const danger = action.color === 'danger';
    const run = () =>
        options.optimistic
            ? optimistically(props)
            : router.post(runUrl(url, options.version), body(options.selection, options.input ?? {}), {
                  ...(options.only && { only: options.only }),
                  preserveScroll: true,
                  invalidateCacheTags: resourceCacheTag(slug),
                  onStart: () => setProcessing(true),
                  onFinish: () => setProcessing(false),
                  onSuccess: (page) => !failed(page) && succeeded(props),
              });
    return (
        <AlertDialog
            open={open}
            onOpenChange={(next) => !processing && onOpenChange(next)}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <AlertDialogContent
                className={modalWidth(action.modalWidth, 'md')}
                initialFocus={() => (danger ? heading.current : submit.current)}
                finalFocus={finalFocus}
            >
                <AlertDialogHeader className={alignment.header}>
                    <ModalIcon action={action} media />
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {text.heading}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {text.description ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel disabled={processing}>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={action.color ? colorClass(action.color, 'solid') : undefined}
                        disabled={processing || loaded.loading}
                        aria-busy={processing || loaded.loading || undefined}
                        onClick={run}
                    >
                        <PendingLabel pending={processing || loaded.loading}>{text.submit}</PendingLabel>
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

/**
 * The modal of an action with content, fields or footer actions: a dialog centred in the window from `sm` up and a
 * bottom sheet below it, or a slide-over. Its header and its buttons stay in view as its body scrolls in a slide-over,
 * and in a dialog with `stickyModalHeader` or `stickyModalFooter`; any other dialog scrolls as a whole. Its buttons sit
 * in one row, the action's own first, and those that the row has no room for move into its "More" menu. Closing it once the user has changed a field asks first, when the panel alerts on unsaved changes, and
 * `withoutClosingByClickingAway` keeps a click outside it from closing it at all.
 *
 * The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a field
 * asks for it with `autofocus`. A modal without a field to fill, such as one that shows the record to approve, asks to
 * confirm as a confirmation does, with the focus on its button, unless the action is a danger one.
 */
function FormModal(props: ModalProps) {
    const { action, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const alerts = usePage().props.panel.unsavedChangesAlerts ?? false;
    const dirty = useRef(false);
    const [asking, setAsking] = useState(false);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const heading = useRef<HTMLHeadingElement>(null);
    const submitButton = useRef<HTMLButtonElement>(null);
    const fields = shownFields(action.schema ?? [], 'create');
    const autofocus = fields.find((field) => field.autofocus)?.name;
    const confirms = fields.length === 0 && action.color !== 'danger';
    const initialFocus = () =>
        (autofocus ? document.getElementById(autofocus) : null) ??
        (confirms ? submitButton.current : null) ??
        heading.current;
    // A modal that loads the record opens on its heading, and moves to its button once the button shows.
    const focusLoaded = () => {
        if (confirms && document.activeElement === heading.current) submitButton.current?.focus();
    };
    const close = (next: boolean) => {
        if (!next && alerts && dirty.current) {
            setAsking(true);
        } else {
            onOpenChange(next);
        }
    };
    const root = {
        open,
        onOpenChange: close,
        onOpenChangeComplete: (next: boolean) => !next && onClosed(),
        closeOnOutsidePress: action.withoutClosingByClickingAway !== true,
    };
    const icon = <ModalIcon action={action} />;
    const discard = (
        <DiscardDialog
            open={asking}
            onKeep={() => setAsking(false)}
            onDiscard={() => {
                setAsking(false);
                onOpenChange(false);
            }}
        />
    );
    const content = (className: string, footer: (toolbar: ReactNode) => ReactNode) =>
        loaded.loading ? (
            <div className="flex justify-center py-6" aria-busy>
                <LoaderCircleIcon className="animate-spin text-muted-foreground" />
                <span className="sr-only">{t('actions.modal.loading', { label: text.heading })}</span>
            </div>
        ) : (
            <ActionForm
                {...props}
                submit={text.submit}
                submitButton={submitButton}
                onShown={focusLoaded}
                className={className}
                footer={footer}
                close={close}
                dirty={dirty}
            />
        );

    if (action.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = (action.slideOverPosition === 'start') !== rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent
                    side={side}
                    className={cn('@container', modalWidth(action.modalWidth, 'md'))}
                    initialFocus={initialFocus}
                    finalFocus={finalFocus}
                >
                    <SheetHeader className={cn('pe-12', alignment.header)}>
                        {icon}
                        <SheetTitle ref={heading} tabIndex={-1} className="outline-none">
                            {text.heading}
                        </SheetTitle>
                        {text.description && <SheetDescription>{text.description}</SheetDescription>}
                    </SheetHeader>
                    {content('flex-1 overflow-y-auto px-4', (toolbar) => (
                        <SheetFooter>{toolbar}</SheetFooter>
                    ))}
                    {discard}
                </SheetContent>
            </Sheet>
        );
    }
    const sticky = action.stickyModalHeader || action.stickyModalFooter;
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(action.modalWidth, '2xl'))}
                initialFocus={initialFocus}
                finalFocus={finalFocus}
            >
                <DialogHeader className={cn('pe-8', alignment.header)}>
                    {icon}
                    <DialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {text.heading}
                    </DialogTitle>
                    {text.description && <DialogDescription>{text.description}</DialogDescription>}
                </DialogHeader>
                {content(sticky ? 'min-h-0 flex-1 overflow-y-auto' : '', (toolbar) => (
                    <DialogFooter>{toolbar}</DialogFooter>
                ))}
                {discard}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/** Asks whether to close a modal whose fields the user changed, which loses the changes. */
function DiscardDialog({ open, onKeep, onDiscard }: { open: boolean; onKeep: () => void; onDiscard: () => void }) {
    const t = useTranslator();
    return (
        <AlertDialog open={open} onOpenChange={(next) => !next && onKeep()}>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('actions.modal.unsaved.heading')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('actions.modal.unsaved.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.modal.unsaved.keep')}</AlertDialogCancel>
                    <AlertDialogAction variant="destructive" onClick={onDiscard}>
                        {t('actions.modal.unsaved.discard')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

type ActionFormProps = ModalProps & {
    submit: string;
    submitButton: RefObject<HTMLButtonElement | null>;
    /** Runs once the form shows, after the record that the modal loads has arrived. */
    onShown: () => void;
    /** The classes of the body's container, which scrolls when the header and the buttons stay in view. */
    className: string;
    /** Places the row of the modal's buttons in the modal's footer. */
    footer: (toolbar: ReactNode) => ReactNode;
    /** Closes the modal, asking first when the user changed a field. */
    close: (open: boolean) => void;
    /** Whether the user changed a field, which the modal reads as it closes. */
    dirty: RefObject<boolean>;
};

/** A footer action that the user opened, over the modal, with its parent's input and the button that opened it. */
type Stacked = { action: Action; input: FormStoreValues; trigger: HTMLElement };

/**
 * The modal's content and fields, on a form store of their own that starts from their fill or defaults each time the
 * modal opens, and that submits their values as the action's input. A wizard's steps, and a footer action before its
 * modal opens, validate the input on the server first (Precognition), which runs nothing.
 *
 * A footer action opens its modal over this one, starting from this modal's validated input, and runs in its place: once
 * it has run, both close.
 */
function ActionForm(props: ActionFormProps) {
    const {
        action,
        url,
        resourceUrl,
        slug,
        uploads,
        options,
        loaded,
        onOpenChange,
        submit,
        submitButton,
        onShown,
        className,
        footer,
        close,
        dirty,
    } = props;
    const t = useTranslator();
    const components: Component[] = action.schema ?? [];
    const fill = loaded.modal?.fill;
    const store = useFormStore(components, 'create', fill ? filled(components, fill) : undefined, {
        method: 'post',
        url,
        ...((options.selection || options.input) && {
            wrap: (input) => body(options.selection, { ...input, ...options.input }),
        }),
    });
    const [stacked, setStacked] = useState<Stacked | null>(null);
    const [stackedOpen, setStackedOpen] = useState(false);
    const content = loaded.modal?.content;
    const busy = store.processing || store.validating;
    const target = uploads && actionUploadTarget(uploads, slug, resourceUrl, url);
    useUnsavedChanges(store.isDirty);
    useEffect(() => {
        dirty.current = store.isDirty;
    }, [store.isDirty]);
    useEffect(onShown, []);

    const openFooter = (footerAction: Action, trigger: HTMLElement) => {
        const input = store.submitted;
        const opened = () => {
            setStacked({ action: footerAction, input, trigger });
            setStackedOpen(true);
        };
        const names = store.fields.map(({ name }) => name);
        if (store.validate && names.length > 0) {
            store.validate(names, opened);
        } else {
            opened();
        }
    };

    const cancel = (
        <Button type="button" variant="outline" disabled={store.processing} onClick={() => close(false)}>
            {t('actions.cancel')}
        </Button>
    );
    // A wizard in the modal may name its submit button itself.
    const submitControl = (label = submit) => (
        <SubmitButton
            ref={submitButton}
            className={action.color ? colorClass(action.color, 'solid') : undefined}
            pending={store.processing}
            disabled={busy}
        >
            {label}
        </SubmitButton>
    );
    const footerControl = (footerAction: Action) => (
        <Button
            key={footerAction.name}
            type="button"
            variant="outline"
            disabled={busy}
            onClick={(event) => openFooter(footerAction, event.currentTarget)}
        >
            <ActionIcon action={footerAction} />
            {actionLabel(footerAction, t)}
        </Button>
    );
    const run = (label?: string) => (
        <>
            {action.extraFooterActions?.map(footerControl)}
            {submitControl(label)}
        </>
    );
    const wizard = hasWizard(components);
    // The row of buttons under a modal without a wizard, by priority: the action's own, its footer actions, Cancel.
    const items: ToolbarItem[] = [
        {
            key: 'submit',
            control: submitControl(),
            menuItem: (
                <DropdownMenuItem disabled={busy} onClick={() => submitButton.current?.click()}>
                    {submit}
                </DropdownMenuItem>
            ),
        },
        ...(action.extraFooterActions ?? []).map((footerAction) => ({
            key: footerAction.name,
            control: footerControl(footerAction),
            menuItem: (
                <DropdownMenuItem disabled={busy} onClick={(event) => openFooter(footerAction, event.currentTarget)}>
                    <ActionIcon action={footerAction} />
                    {actionLabel(footerAction, t)}
                </DropdownMenuItem>
            ),
        })),
        {
            key: 'cancel',
            control: cancel,
            menuItem: (
                <DropdownMenuItem disabled={store.processing} onClick={() => close(false)}>
                    {t('actions.cancel')}
                </DropdownMenuItem>
            ),
        },
    ];

    return (
        <>
            <form
                className="contents"
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    if (options.optimistic) return optimistically(props);
                    store.submit(
                        'post',
                        runUrl(url, options.version),
                        {
                            ...(options.only && { only: options.only }),
                            preserveScroll: true,
                            invalidateCacheTags: resourceCacheTag(slug),
                            onSuccess: (page) => !failed(page) && succeeded(props),
                        },
                        (input) => body(options.selection, { ...input, ...options.input }),
                    );
                }}
            >
                <FieldGroup className={className}>
                    {action.modalContent && content && (
                        <InfolistRenderer
                            infolist={action.modalContent}
                            record={content.values}
                            entryUrls={content.urls}
                        />
                    )}
                    <WizardActions value={{ submit: run, cancel, local: true }}>
                        <FormRenderer
                            store={store}
                            resourceUrl={resourceUrl}
                            optionLabels={loaded.modal?.optionLabels as OptionLabels | undefined}
                            columns={{}}
                            files={target && { target }}
                        />
                    </WizardActions>
                </FieldGroup>
                {!wizard && footer(<Toolbar items={items} className={cn('w-full', alignmentOf(action).footer)} />)}
            </form>
            {stacked && (
                <ActionModal
                    action={stacked.action}
                    url={`${url}.${encodeURIComponent(stacked.action.name)}`}
                    resourceUrl={resourceUrl}
                    slug={slug}
                    uploads={uploads}
                    options={{
                        only: options.only,
                        modalFrom: options.modalFrom,
                        onSuccess: () => {
                            onOpenChange(false);
                            options.onSuccess?.();
                        },
                    }}
                    parentInput={stacked.input}
                    open={stackedOpen}
                    onOpenChange={setStackedOpen}
                    finalFocus={() => (stacked.trigger.isConnected ? stacked.trigger : null)}
                    onClosed={() => setStacked(null)}
                />
            )}
        </>
    );
}

/** The values that the modal's fields start from: the fill's, and the defaults of the fields that it leaves out. */
function filled(components: Component[], fill: Record<string, unknown>): Record<string, unknown> {
    return Object.fromEntries(
        shownFields(components, 'create').map((field) => [
            field.name,
            field.name in fill ? fill[field.name] : field.default,
        ]),
    );
}

/** The classes that align the modal's header and buttons (see `ALIGNMENTS`). */
function alignmentOf(action: Action) {
    if (action.modalAlignment) return ALIGNMENTS[action.modalAlignment];
    return action.modalWidth === 'sm' ? ALIGNMENTS.center : UNALIGNED;
}

/**
 * The icon beside the modal's heading: its `modalIcon`, or a danger action's warning sign, in its `modalIconColor` or
 * the action's colour. Any other action shows none unless it sets one, so that only a destructive step warns. A
 * confirmation shows it as the alert dialog's media, beside its heading and description.
 */
function ModalIcon({ action, media = false }: { action: Action; media?: boolean }) {
    if (!action.modalIcon && action.color !== 'danger') return null;
    const color = action.modalIconColor ?? action.color;
    const className = cn('shrink-0 rounded-full', color ? colorClass(color, 'subtle') : 'bg-muted');
    const icon = action.modalIcon ? (
        <Icon name={action.modalIcon} className="size-5" />
    ) : (
        <TriangleExclamationPointIcon className="size-5" />
    );
    return media ? (
        <AlertDialogMedia className={className} aria-hidden>
            {icon}
        </AlertDialogMedia>
    ) : (
        <span className={cn('inline-flex size-10 items-center justify-center', className)} aria-hidden>
            {icon}
        </span>
    );
}

/**
 * Runs an optimistic action, which has no input, and closes its modal as the run starts, since the page shows the
 * outcome at once (see `runOptimistic`).
 */
function optimistically({ url, slug, options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    runOptimistic(url, slug, options);
}

/** Closes the modal once its action has run, and runs what follows the run. */
function succeeded({ options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    options.onSuccess?.();
}

/**
 * The modal's heading, description and submit label: the page's wording, then the record's, then the action's. Without
 * them, the heading names the action and the record it runs on, a form's modal describes nothing that the heading
 * doesn't say (a confirmation asks whether to go on), and the button says what the action does, by its label.
 */
function modalText(action: Action, options: RunOptions, t: Translator, modal?: RecordModal) {
    const label = actionLabel(action, t, options.selection !== undefined);
    return {
        heading:
            options.heading ??
            modal?.heading ??
            action.modalHeading ??
            (options.record ? t('actions.modal.heading_record', { label, record: options.record }) : label),
        description: options.description ?? modal?.description ?? action.modalDescription,
        submit: action.modalSubmitActionLabel ?? options.submit ?? actionLabel(action, t),
    };
}
