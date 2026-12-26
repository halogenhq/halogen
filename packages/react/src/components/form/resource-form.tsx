import {
    formDraftKey,
    failed,
    isBuiltin,
    listOf,
    recordKey,
    recordUrl,
    rememberDraft,
    resourceCacheTag,
    restoreDraft,
    shownFields,
    withList,
    type ActionsEndpoint,
    type Component,
    type FileDetailsByPath,
    type FileUrls,
    type FormEndpoint,
    type FormValues,
    type LiveEndpoint,
    type OptionLabels,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
    type SaveButton,
} from '@halogenhq/core';
import { fieldOf, focusError } from '@halogenhq/core/form-control';
import { cardsWidth, isOneCard } from '@halogenhq/core/page-cards';
import { usePage } from '@inertiajs/react';
import { useMemo, useRef, useState } from 'react';
import { FormActionsBar, FormStatus } from '@/components/form/form-actions-bar';
import { FormRenderer } from '@/components/form/form-renderer';
import { SaveButtons } from '@/components/form/save-buttons';
import { PanelLink } from '@/components/panel-link';
import { Banner } from '@/components/patterns/banner';
import { FormCard } from '@/components/patterns/form-card';
import { hasWizard, WizardActions } from '@/components/layouts/wizard-actions';
import { LiveFieldsContext, RecordPresence, type LiveFields } from '@/components/presence-avatars';
import { RecordChangedBanner } from '@/components/record-changed-banner';
import { SuggestionsBanner, useFormOffer } from '@/components/form/suggestions';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { useFieldFocus } from '@/hooks/use-field-focus';
import { useFormStatus } from '@/hooks/use-form-status';
import { HostFormProvider } from '@/hooks/use-form-context';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { useBrowserState } from '@/hooks/use-hydrated';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useLiveRecord } from '@/hooks/use-live-record';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { formWidth } from '@/lib/form-width';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyExport(() => import('@/components/form/conflict-dialog'), 'ConflictDialog');

type Props = {
    resource: Resource;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // By the entry's name.
    entryUrls?: Record<string, string>;
    // What each action that runs on the server is for the user, by name.
    formActions?: Record<string, RecordActionState>;
};

// The submit button that creates the record and returns to a blank create form.
const ANOTHER = 'another';

// A locked form, whose record the server refuses to save, shows no save button, binds no shortcut, never autosaves and
// validates nothing, so that its wizard moves between steps freely. A collaborative field's edits start no autosave: its
// shared draft keeps them, and only a save publishes them. A save that the network fails goes again once the browser is
// back online, which the record's version keeps from overwriting a later save. A live form tells the others
// the field that its user is in, never its value, and another user's save reloads the record alone, whose changes go
// into the fields that the user left alone.
export function ResourceForm(props: Props) {
    const { resource, record } = props;
    const draftKey = formDraftKey(resource.slug, record && recordKey(resource, record));
    const [draft, setDraft] = useBrowserState(
        () => undefined,
        () => restoreDraft(draftKey, record?.version),
    );
    // The form starts over from the record's values as its draft goes, and from the draft as it comes, once the server's
    // page has hydrated.
    return (
        <DraftedForm
            key={draft ? 'draft' : 'record'}
            {...props}
            draft={draft}
            draftKey={draftKey}
            onDiscard={() => setDraft(undefined)}
        />
    );
}

function DraftedForm({
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    formActions = {},
    draft,
    draftKey,
    onDiscard,
}: Props & { draft: FormValues | undefined; draftKey: string; onDiscard: () => void }) {
    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const url = record ? recordUrl(base, resource, record) : base;
    // A save that the network drops keeps the form's values, unsaved, and the form's status says so.
    const options = { invalidateCacheTags: resourceCacheTag(resource.slug), onNetworkError: () => false };
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: withList(url, url, listOf(page.url)), options }
        : { method: 'post', url, options };
    const live: LiveEndpoint = record
        ? {
              url: `${base}/form-state`,
              action: 'update',
              key: recordKey(resource, record),
          }
        : { url: `${base}/form-state`, action: 'create' };
    const actions: ActionsEndpoint = {
        ...live,
        url: `${base}/form-actions`,
        states: formActions,
    };
    const locked = !!resource.form.locked;
    const delay = record && !locked ? resource.autosave : undefined;
    const channel = record ? (page.props as { presence?: string | null }).presence : undefined;
    // The fields whose value is a shared document's, as a collaborative editor's is in a live form of a panel that
    // broadcasts.
    const isShared = !!channel && !!panel.broadcasting;
    const shared = useMemo(
        () => new Set(isShared ? collaborativeFields(resource.form.components) : []),
        [isShared, resource.form.components],
    );
    // A locked record takes no save, so its form validates nothing either, and its wizard moves freely between steps.
    const store = useFormStore({
        components: resource.form.components,
        operation: record ? 'edit' : 'create',
        record,
        endpoint: locked ? undefined : endpoint,
        live,
        actions,
        draft,
        draftKey,
        autosave: delay === undefined ? undefined : { delay, except: shared },
        locales: resource.form.locales,
        saveButtons: resource.form.saveButtons,
        address: page.url,
    });
    const fields = useFormSelector(store, (form) => form.fields);
    const busy = useFormSelector(store, (form) => form.processing || form.uploading);
    const autosave = useFormSelector(store, (form) => form.autosave);
    const status = useFormStatus(store);
    const { saving: processing, isDirty } = status;
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    const recordConflicts = useFormSelector(store, (form) => form.recordConflicts);
    useUnsavedChanges(isDirty);
    useFormOffer(store, resource, record);
    const presence = useFieldFocus(panel.broadcasting, channel, fields);
    const change = useLiveRecord(store, resource.slug, presence);
    const [reviewing, setReviewing] = useState(false);
    const names = useMemo(() => new Set(fields.map(({ name }) => name)), [fields]);
    const { focusedOn } = presence;
    const liveFields = useMemo<LiveFields | null>(
        () =>
            channel
                ? {
                      focusedOn,
                      conflictOf: (id) =>
                          recordConflicts.some(({ field }) => field.name === id) ? { by: change?.by } : undefined,
                      review: () => setReviewing(true),
                      record: { url, presence: channel },
                  }
                : null,
        [channel, url, focusedOn, recordConflicts, change],
    );
    const form = useRef<HTMLFormElement>(null);
    // Where the user was before the form's status.
    const focused = useRef<Element>(null);
    // What sent the last save: the form's own, "Create and add another" or one of the form's save buttons.
    const [sender, setSender] = useState<'save' | 'another' | SaveButton>('save');
    const save = useRef<HTMLButtonElement>(null);
    const wizard = hasWizard(resource.form.components);
    const operation = record ? 'edit' : 'create';
    const oneCard = !wizard && !resource.formActionsAreSticky && isOneCard(resource.form, operation);

    useKeyBindings(
        wizard || locked
            ? []
            : [
                  {
                      id: 'halogen:save',
                      label: t(record ? 'resources.form.save' : 'resources.form.create'),
                      keys: 'mod+s',
                      isEnabled: () => !busy,
                      run: () => form.current?.requestSubmit(save.current),
                  },
              ],
    );

    // A save that the user sent, rather than the autosave, shows on the button that sent it.
    const sent = processing && autosave !== 'saving' ? sender : null;
    const size = wizard || oneCard ? 'default' : 'lg';
    // A wizard may name the save button itself.
    const submit = (label?: string) =>
        !locked && (
            <>
                <SubmitButton
                    ref={save}
                    size={size}
                    pending={sent === 'save'}
                    disabled={busy}
                    focusableWhenDisabled={processing}
                >
                    {label ?? t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
                {!record && resource.table.createAnother && (
                    <SubmitButton
                        name={ANOTHER}
                        size={size}
                        variant="outline"
                        pending={sent === 'another'}
                        disabled={busy}
                    >
                        {t('resources.form.create_another')}
                    </SubmitButton>
                )}
                <SaveButtons
                    store={store}
                    size={size}
                    sent={typeof sent === 'object' ? sent?.name : undefined}
                    disabled={busy}
                    onPress={(button, element) => {
                        setSender(button);
                        store.saveWith(button, {
                            ...options,
                            // The form then holds what the button sets, so the button goes.
                            onSuccess: () => document.activeElement === element && save.current?.focus(),
                        });
                    }}
                />
            </>
        );
    const cancel = (
        <Button variant="outline" size={size} render={<PanelLink href={base} />}>
            {t('actions.cancel')}
        </Button>
    );

    const statusLine = !locked && (
        <FormStatus
            {...status}
            onRetry={() => {
                // The button goes with the failure.
                save.current?.focus();
                store.retry();
            }}
            onNextError={wizard ? undefined : () => form.current && focusError(form.current, focused.current)}
        />
    );
    const buttons = (
        <>
            {submit()}
            {cancel}
            {statusLine}
        </>
    );
    const controls = (
        <FormRenderer
            store={store}
            resourceUrl={base}
            optionLabels={optionLabels}
            entryUrls={entryUrls}
            columns={resource.form.columns}
            recordKey={record ? recordKey(resource, record) : undefined}
            files={{
                target: {
                    resource: resource.slug,
                    record: record && recordKey(resource, record),
                },
                urls: fileUrls,
                downloadUrls,
                details: fileDetails,
            }}
            tableOfContents={resource.form.tableOfContents}
            fillsPage
        />
    );

    return (
        // The handlers follow the focus inside the form, and take no key or click.
        // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-interactions
        <form
            ref={form}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (locked) return;
                const another =
                    !record && (event.nativeEvent as SubmitEvent).submitter?.getAttribute('name') === ANOTHER;
                setSender(another ? 'another' : 'save');
                if (another) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, {
                        ...options,
                        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
                    });
                } else {
                    store.submit(endpoint.method, endpoint.url, options);
                }
            }}
            onFocus={(event) => {
                if (!event.target.closest('[data-form-status]')) focused.current = event.target;
                if (form.current) presence.focus(fieldOf(event.target, form.current, names));
            }}
            onBlur={(event) => {
                if (!form.current?.contains(event.relatedTarget)) presence.focus(null);
            }}
            className={formWidth(resource.form)}
        >
            <div className="flex flex-col gap-3 sm:gap-5">
                <RecordPresence presence={presence} />
                <RecordChangedBanner
                    change={change}
                    conflicts={recordConflicts.length}
                    onReview={() => setReviewing(true)}
                />
                <SuggestionsBanner store={store} />
                {draft && isDirty && (
                    <Banner
                        actions={
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                onClick={() => {
                                    rememberDraft(draftKey, fields, null, record?.version);
                                    onDiscard();
                                }}
                            >
                                {t('resources.form.discard_draft')}
                            </Button>
                        }
                    >
                        {t('resources.form.draft_restored')}
                    </Banner>
                )}
                <HostFormProvider value={store}>
                    <RenderHook hook="formStart" />
                </HostFormProvider>
                <WizardActions
                    value={{
                        submit,
                        cancel: (
                            <>
                                {cancel}
                                {statusLine}
                            </>
                        ),
                    }}
                >
                    <LiveFieldsContext value={liveFields}>
                        {oneCard ? (
                            <div className={cardsWidth(resource.form.components, operation)}>
                                <FormCard footer={buttons}>{controls}</FormCard>
                            </div>
                        ) : (
                            controls
                        )}
                    </LiveFieldsContext>
                </WizardActions>
                <HostFormProvider value={store}>
                    <RenderHook hook="formEnd" />
                </HostFormProvider>
                {!wizard && !oneCard && (
                    <FormActionsBar
                        sticky={!!resource.formActionsAreSticky}
                        className={cardsWidth(resource.form.components, operation)}
                    >
                        {buttons}
                    </FormActionsBar>
                )}
            </div>
            <Suspense>
                {conflicts.length > 0 && (
                    <ConflictDialog
                        conflicts={conflicts}
                        onResolve={store.resolveConflicts}
                        onDismiss={store.dismissConflicts}
                    />
                )}
                {reviewing && recordConflicts.length > 0 && (
                    <ConflictDialog
                        conflicts={recordConflicts}
                        saves={false}
                        onResolve={(theirs) => {
                            store.resolveRecordConflicts(theirs);
                            setReviewing(false);
                        }}
                        onDismiss={() => setReviewing(false)}
                    />
                )}
            </Suspense>
        </form>
    );
}

function collaborativeFields(components: Component[]): string[] {
    return shownFields(components, 'edit').flatMap((field) =>
        isBuiltin(field) && field.component === 'RichEditor' && field.collaborative ? [field.name] : [],
    );
}
