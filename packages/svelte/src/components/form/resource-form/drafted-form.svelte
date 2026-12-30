<script module lang="ts">
    import { isBuiltin, shownFields, type Component } from '@halogenhq/core';
    import { lazyPart } from '@/lib/lazy';

    // Loaded with the first save that another overtook.
    const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.svelte'), 'ConflictDialog');

    function collaborativeFields(components: Component[]): string[] {
        return shownFields(components, 'edit').flatMap((field) =>
            isBuiltin(field) && field.component === 'RichEditor' && field.collaborative ? [field.name] : [],
        );
    }
</script>

<script lang="ts">
    import {
        failed,
        listOf,
        recordKey,
        recordUrl,
        rememberDraft,
        resourceCacheTag,
        withList,
        type FormEndpoint,
        type FormValues,
        type SaveButton,
    } from '@halogenhq/core';
    import { fieldOf, focusError } from '@halogenhq/core/form-control';
    import { cardsWidth, isOneCard } from '@halogenhq/core/page-cards';
    import { usePage } from '@inertiajs/svelte';
    import { setContext, untrack } from 'svelte';
    import FormActionsBar from '@/components/form/form-actions-bar.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import FormStatus from '@/components/form/form-status.svelte';
    import { SuggestionsBanner, useFormOffer } from '@/components/form/suggestions';
    import { hasWizard, WIZARD_ACTIONS, type WizardActions } from '@/components/layouts/wizard-actions';
    import PanelLink from '@/components/panel-link.svelte';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import FormCard from '@/components/patterns/form-card.svelte';
    import { LIVE_FIELDS, RecordPresence, type LiveFields } from '@/components/presence-avatars';
    import RecordChangedBanner from '@/components/record-changed-banner.svelte';
    import { RenderHook } from '@/components/render-hook';
    import Suspense from '@/components/suspense.svelte';
    import { formWidth } from '@/lib/form-width';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useFieldFocus } from '@/lib/use-field-focus.svelte';
    import { useFormStatus } from '@/lib/use-form-status.svelte';
    import { provideHostForm } from '@/lib/use-form-context';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';
    import { useKeyBindings } from '@/lib/use-key-bindings.svelte';
    import { useLiveRecord } from '@/lib/use-live-record.svelte';
    import { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';
    import type { ResourceFormProps } from './props';
    import SubmitButtons, { ANOTHER } from './submit-buttons.svelte';

    let {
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
    }: ResourceFormProps & { draft?: FormValues; draftKey: string; onDiscard: () => void } = $props();
    const page = usePage<{ presence?: string | null }>();
    const panel = usePanel();
    const t = useTranslator();

    const base = $derived(`${panel.current.path}/${resource.slug}`);
    const url = $derived(record ? recordUrl(base, resource, record) : base);
    const key = $derived(record ? recordKey(resource, record) : undefined);
    // A save that the network drops keeps the form's values, unsaved, and the form's status says so.
    const options = $derived({ invalidateCacheTags: resourceCacheTag(resource.slug), onNetworkError: () => false });
    const endpoint = $derived.by((): FormEndpoint =>
        record
            ? { method: 'patch', url: withList(url, url, listOf(page.url)), options }
            : { method: 'post', url, options },
    );
    const live = $derived.by(() => {
        const address = `${base}/form-state`;
        return key === undefined
            ? { url: address, action: 'create' as const }
            : { url: address, action: 'update' as const, key };
    });
    const locked = $derived(!!resource.form.locked);
    const channel = $derived(record ? page.props.presence : undefined);

    // The fields whose value is a shared document's, as a collaborative editor's is in a live form of a panel that
    // broadcasts.
    const shared = $derived(
        new Set(channel && panel.current.broadcasting ? collaborativeFields(resource.form.components) : []),
    );
    // A locked record takes no save, so its form validates nothing either, and its wizard moves freely between steps.
    const store = useFormStore(() => {
        const delay = record && !locked ? resource.autosave : undefined;
        return {
            components: resource.form.components,
            operation: record ? 'edit' : 'create',
            record,
            entryStatesOn: 'edit',
            endpoint: locked ? undefined : endpoint,
            live,
            actions: { ...live, url: `${base}/form-actions`, states: formActions },
            draft,
            draftKey,
            autosave: delay === undefined ? undefined : { delay, except: shared },
            locales: resource.form.locales,
            saveButtons: resource.form.saveButtons,
            address: page.url,
        };
    });
    provideHostForm(store);
    const fields = useFormSelector(store, (form) => form.fields);
    const busy = useFormSelector(store, (form) => form.processing || form.uploading);
    const autosave = useFormSelector(store, (form) => form.autosave);
    const offered = useFormSelector(store, (form) => form.saveButtons);
    const status = useFormStatus(store);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    const recordConflicts = useFormSelector(store, (form) => form.recordConflicts);
    useUnsavedChanges(() => status.isDirty.current);
    useFormOffer(
        store,
        () => resource,
        () => record,
    );
    const presence = useFieldFocus(
        () => panel.current.broadcasting,
        () => channel,
        () => fields.current,
    );
    const change = useLiveRecord(store, () => resource.slug, presence);
    let reviewing = $state(false);
    const names = $derived(new Set(fields.current.map(({ name }) => name)));

    if (untrack(() => channel)) {
        setContext<LiveFields>(LIVE_FIELDS, {
            focusedOn: (id) => presence.snapshot.current.focusedOn(id),
            conflictOf: (id) =>
                recordConflicts.current.some(({ field }) => field.name === id) ? { by: change.current?.by } : undefined,
            review: () => (reviewing = true),
            get record() {
                return { url, presence: channel! };
            },
        });
    }

    let form: HTMLFormElement;
    // The save button, which the wizard or the form's bar draws.
    let saveButton: HTMLElement | null = null;
    // Where the user was before the form's status.
    let focused: Element | null = null;
    // What sent the last save: the form's own, "Create and add another" or one of the form's save buttons.
    let sender = $state.raw<'save' | 'another' | SaveButton>('save');
    const wizard = $derived(hasWizard(resource.form.components));
    const operation = $derived(record ? 'edit' : 'create');
    const oneCard = $derived(!wizard && !resource.formActionsAreSticky && isOneCard(resource.form, operation));

    function holdSave(element: HTMLElement) {
        saveButton = element;
        return () => {
            if (saveButton === element) saveButton = null;
        };
    }

    useKeyBindings(() =>
        wizard || locked
            ? []
            : [
                  {
                      id: 'halogen:save',
                      label: t(record ? 'resources.form.save' : 'resources.form.create'),
                      keys: 'mod+s',
                      isEnabled: () => !busy.current,
                      run: () => form.requestSubmit(saveButton),
                  },
              ],
    );

    // A save that the user sent, rather than the autosave, shows on the button that sent it.
    const sent = $derived(status.saving.current && autosave.current !== 'saving' ? sender : null);
    const size = $derived(wizard || oneCard ? 'default' : 'lg');

    function retry() {
        // The button goes with the failure.
        saveButton?.focus();
        store.retry();
    }

    function onsubmit(event: SubmitEvent) {
        event.preventDefault();
        if (locked) return;
        const another = !record && event.submitter?.getAttribute('name') === ANOTHER;
        sender = another ? 'another' : 'save';
        if (!another) {
            store.submit(endpoint.method, endpoint.url, options);
            return;
        }
        // The server returns to this page, whose form then starts over blank unless the save failed.
        store.submit('post', `${base}?_another=1`, {
            ...options,
            preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
        });
    }

    function saveWith(button: SaveButton, element: HTMLElement) {
        sender = button;
        store.saveWith(button, {
            ...options,
            // The form then holds what the button sets, so the button goes.
            onSuccess: () => {
                if (document.activeElement === element) saveButton?.focus();
            },
        });
    }

    function onfocusin(event: FocusEvent) {
        // The browser may focus a field before `form` is held, as the page hydrates.
        const target = event.target as Element;
        if (!target.closest('[data-form-status]')) focused = target;
        presence.focus(fieldOf(target, event.currentTarget as Element, names));
    }

    function onfocusout(event: FocusEvent) {
        if (!form.contains(event.relatedTarget as Node | null)) presence.focus(null);
    }

    function discardDraft() {
        rememberDraft(draftKey, fields.current, null, record?.version);
        onDiscard();
    }

    function resolveRecordConflicts(theirs: string[]) {
        store.resolveRecordConflicts(theirs);
        reviewing = false;
    }

    setContext<WizardActions>(WIZARD_ACTIONS, { submit, cancel: cancelAndStatus });
</script>

{#snippet submit(label?: string)}
    {#if !locked}
        <SubmitButtons
            {label}
            {size}
            edits={!!record}
            createsAnother={!record && !!resource.table.createAnother}
            saveButtons={offered.current}
            {sent}
            processing={status.saving.current}
            busy={busy.current}
            onPress={saveWith}
            {holdSave}
        />
    {/if}
{/snippet}

{#snippet cancelAndStatus()}
    <Button variant="outline" {size}>
        {#snippet render({ props })}<PanelLink {...props} href={base}>{t('actions.cancel')}</PanelLink>{/snippet}
    </Button>
    {#if !locked}
        <FormStatus
            saving={status.saving.current}
            failure={status.failure.current}
            errors={status.errors.current}
            isDirty={status.isDirty.current}
            saved={status.saved.current}
            onRetry={retry}
            onNextError={wizard ? undefined : () => focusError(form, focused)}
        />
    {/if}
{/snippet}

{#snippet buttons()}{@render submit()}{@render cancelAndStatus()}{/snippet}

{#snippet formFields()}
    <FormRenderer
        {store}
        resourceUrl={base}
        {optionLabels}
        {entryUrls}
        columns={resource.form.columns}
        recordKey={key}
        files={{
            target: { resource: resource.slug, record: key },
            urls: fileUrls,
            downloadUrls,
            details: fileDetails,
        }}
        tableOfContents={resource.form.tableOfContents}
        fillsPage
    />
{/snippet}

<form bind:this={form} novalidate class={formWidth(resource.form)} {onsubmit} {onfocusin} {onfocusout}>
    <div class="flex flex-col gap-3 sm:gap-5">
        <RecordPresence {presence} />
        <RecordChangedBanner
            change={change.current}
            conflicts={recordConflicts.current.length}
            onReview={() => (reviewing = true)}
        />
        <SuggestionsBanner {store} />
        {#if draft && status.isDirty.current}
            <Banner>
                {t('resources.form.draft_restored')}
                {#snippet actions()}
                    <Button type="button" variant="outline" size="sm" onclick={discardDraft}>
                        {t('resources.form.discard_draft')}
                    </Button>
                {/snippet}
            </Banner>
        {/if}
        <RenderHook hook="formStart" />
        {#if oneCard}
            <div class={cardsWidth(resource.form.components, operation)}>
                <FormCard footer={buttons}>{@render formFields()}</FormCard>
            </div>
        {:else}
            {@render formFields()}
        {/if}
        <RenderHook hook="formEnd" />
        {#if !wizard && !oneCard}
            <FormActionsBar
                sticky={!!resource.formActionsAreSticky}
                class={cardsWidth(resource.form.components, operation)}
            >
                {@render buttons()}
            </FormActionsBar>
        {/if}
    </div>
    {#if conflicts.current.length > 0}
        <Suspense>
            <ConflictDialog
                conflicts={conflicts.current}
                onResolve={store.resolveConflicts}
                onDismiss={store.dismissConflicts}
            />
        </Suspense>
    {/if}
    {#if reviewing && recordConflicts.current.length > 0}
        <Suspense>
            <ConflictDialog
                conflicts={recordConflicts.current}
                saves={false}
                onResolve={resolveRecordConflicts}
                onDismiss={() => (reviewing = false)}
            />
        </Suspense>
    {/if}
</form>
