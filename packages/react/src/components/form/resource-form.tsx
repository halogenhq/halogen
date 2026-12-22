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
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useMemo, useRef, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormActionsBar } from '@/components/form/form-actions-bar';
import { FormRenderer } from '@/components/form/form-renderer';
import { PanelLink } from '@/components/panel-link';
import { Banner } from '@/components/patterns/banner';
import { hasWizard, WizardActions } from '@/components/layouts/wizard-actions';
import { LiveFieldsContext, RecordPresence, type LiveFields } from '@/components/presence-avatars';
import { RecordChangedBanner } from '@/components/record-changed-banner';
import { SuggestionsBanner, useFormOffer } from '@/components/form/suggestions';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { fieldOf, useFieldFocus } from '@/hooks/use-field-focus';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { useBrowserState } from '@/hooks/use-hydrated';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useLiveRecord } from '@/hooks/use-live-record';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { cn } from '@/lib/cn';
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
// shared draft keeps them, and only a save publishes them. A save that the network fails goes again once when the
// browser is back online, which the record's version keeps from overwriting a later save. A live form tells the others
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
    const invalidateCacheTags = resourceCacheTag(resource.slug);
    const endpoint: FormEndpoint = record
        ? {
              method: 'patch',
              url: withList(url, url, listOf(page.url)),
              options: { invalidateCacheTags },
          }
        : { method: 'post', url };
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
        address: page.url,
    });
    const isDirty = useFormSelector(store, (form) => form.isDirty);
    const fields = useFormSelector(store, (form) => form.fields);
    const processing = useFormSelector(store, (form) => form.processing);
    const busy = useFormSelector(store, (form) => form.processing || form.uploading);
    const autosave = useFormSelector(store, (form) => form.autosave);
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
    const [offline, setOffline] = useState(false);
    const form = useRef<HTMLFormElement>(null);
    // The button that sent the last save, which a retry presses again.
    const [submitter, setSubmitter] = useState<HTMLElement | null>(null);
    const save = useRef<HTMLButtonElement>(null);
    const wizard = hasWizard(resource.form.components);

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

    const retry = () => form.current?.requestSubmit(submitter);
    const onOnline = useEffectEvent(retry);
    useEffect(() => {
        if (!offline) return;
        const again = () => onOnline();
        window.addEventListener('online', again, { once: true });
        return () => window.removeEventListener('online', again);
    }, [offline]);

    // A save that the user sent, rather than the autosave, shows on the button that sent it.
    const sending = processing && autosave !== 'saving';
    const another = sending && submitter?.getAttribute('name') === ANOTHER;
    // A wizard may name the save button itself.
    const submit = (label?: string) =>
        !locked && (
            <>
                <SubmitButton ref={save} pending={sending && !another} disabled={busy}>
                    {label ?? t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
                {!record && resource.table.createAnother && (
                    <SubmitButton name={ANOTHER} variant="outline" pending={another} disabled={busy}>
                        {t('resources.form.create_another')}
                    </SubmitButton>
                )}
            </>
        );
    const cancel = (
        <Button variant="outline" className={cn('h-control', controlSurface)} render={<PanelLink href={base} />}>
            {t('actions.cancel')}
        </Button>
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
                const button = (event.nativeEvent as SubmitEvent).submitter;
                setSubmitter(button);
                setOffline(false);
                // The form keeps its values, unsaved, rather than Inertia's rejecting the visit.
                const onNetworkError = () => {
                    setOffline(true);
                    return false;
                };
                if (record) {
                    store.submit(endpoint.method, endpoint.url, {
                        invalidateCacheTags,
                        onNetworkError,
                    });
                } else if (button?.getAttribute('name') === ANOTHER) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, {
                        invalidateCacheTags,
                        onNetworkError,
                        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
                    });
                } else {
                    store.submit(endpoint.method, endpoint.url, {
                        invalidateCacheTags,
                        onNetworkError,
                    });
                }
            }}
            onFocus={(event) => {
                if (form.current) presence.focus(fieldOf(event.target, form.current, names));
            }}
            onBlur={(event) => {
                if (!form.current?.contains(event.relatedTarget)) presence.focus(null);
            }}
            className={formWidth(resource.form)}
        >
            <div className="flex flex-col gap-sections">
                <RecordPresence presence={presence} />
                <RecordChangedBanner
                    change={change}
                    conflicts={recordConflicts.length}
                    onReview={() => setReviewing(true)}
                />
                <SuggestionsBanner store={store} />
                {offline && (
                    <Banner
                        tone="danger"
                        actions={
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface)}
                                onClick={retry}
                            >
                                {t('network.retry')}
                            </Button>
                        }
                    >
                        {t('resources.form.offline')}
                    </Banner>
                )}
                {draft && isDirty && (
                    <Banner
                        actions={
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface)}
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
                <RenderHook hook="formStart" />
                <WizardActions value={{ submit, cancel }}>
                    <LiveFieldsContext value={liveFields}>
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
                    </LiveFieldsContext>
                </WizardActions>
                <RenderHook hook="formEnd" />
                {!wizard && (
                    <FormActionsBar sticky={!!resource.formActionsAreSticky} isDirty={isDirty} autosave={autosave}>
                        {submit()}
                        {cancel}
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
