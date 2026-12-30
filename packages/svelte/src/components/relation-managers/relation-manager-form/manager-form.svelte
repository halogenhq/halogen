<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Loaded with the first save that another overtook.
    const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.svelte'), 'ConflictDialog');
</script>

<script lang="ts">
    import {
        failed,
        recordKey,
        recordUrl,
        resourceCacheTag,
        type FormEndpoint,
        type LiveEndpoint,
        type SaveButton,
        hasWizard,
    } from '@halogenhq/core';
    import type { Page } from '@inertiajs/core';
    import { usePage } from '@inertiajs/svelte';
    import { setContext, type Component, type Snippet } from 'svelte';
    import FormSkeleton from '@/components/actions/form-skeleton.svelte';
    import FileProps from '@/components/files/file-props.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import SaveButtons from '@/components/form/save-buttons.svelte';
    import { MODAL_FOOTER, WIZARD_ACTIONS, type WizardActions } from '@/components/layouts/wizard-actions';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';
    import { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';
    import type { ManagerFormProps } from './props';

    type Props = ManagerFormProps & {
        title: string;
        // The classes of the part that scrolls.
        body: string;
        footer: Component<{ class?: string; children?: Snippet }>;
        footerClass?: string;
        // In place of the save's or the create's.
        submit?: string;
        // `another` says that the user asked to create another.
        onSaved: (another: boolean) => void;
        onCancel: () => void;
    };

    let {
        title,
        body,
        footer: Footer,
        footerClass,
        resource,
        managerUrl,
        record,
        optionLabels,
        only,
        readOnly,
        lockedForm,
        status,
        submit,
        fileUrls,
        downloadUrls,
        fileDetails,
        onSaved,
        onCancel,
    }: Props = $props();

    const t = useTranslator();
    const page = usePage();
    const panel = usePanel();
    const endpoint = $derived<FormEndpoint>(
        record
            ? { method: 'patch', url: recordUrl(managerUrl, resource, record) }
            : { method: 'post', url: managerUrl },
    );
    // A manager's live fields send their state under its URL, as a simple resource's do under the resource's.
    const live = $derived<LiveEndpoint>(
        record
            ? { url: `${managerUrl}/form-state`, action: 'update', key: recordKey(resource, record) }
            : { url: `${managerUrl}/form-state`, action: 'create' },
    );
    const loading = $derived(status !== undefined);
    const operation = $derived(readOnly ? 'view' : record ? 'edit' : 'create');
    const form = $derived(lockedForm ?? resource.form);
    // The modal opens on the content locale that its page shows, which the page's `?locale=` names.
    const store = useFormStore(() => ({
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
        address: page.url,
    }));
    const processing = useFormSelector(store, (form) => form.processing);
    const offered = useFormSelector(store, (form) => form.saveButtons);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    const changed = useFormSelector(store, (form) => form.isDirty);
    useUnsavedChanges(() => changed.current && !readOnly);
    export const formStore = () => store;

    const files = $derived({
        target: {
            resource: managerUrl.slice(panel.current.path.length + 1),
            record: record && recordKey(resource, record),
        },
        urls: fileUrls ?? {},
        downloadUrls,
        details: fileDetails,
    });

    // The save button that sent the last save, or none for the form's own.
    let pressed = $state<string>();
    const visit = (again = false) => ({
        only,
        preserveScroll: true,
        invalidateCacheTags: resourceCacheTag(resource.slug),
        onSuccess: (page: Page) => {
            if (!failed(page)) onSaved(again);
        },
    });

    function save(again = false) {
        if (readOnly || loading) return;
        pressed = undefined;
        store.submit(endpoint.method, endpoint.url, visit(again));
    }

    function saveWith(button: SaveButton) {
        pressed = button.name;
        store.saveWith(button, visit());
    }

    // A wizard draws the footer's buttons itself, in the modal's footer.
    const wizard = $derived(!readOnly && !loading && hasWizard(form.components));
    let wizardFooter = $state.raw<HTMLElement | null>(null);
    setContext<WizardActions>(WIZARD_ACTIONS, {
        submit: submitControls,
        cancel: cancelButton,
        local: true,
        get footer() {
            return wizardFooter;
        },
    });
</script>

{#snippet cancelButton()}
    <Button type="button" variant="outline" disabled={processing.current} onclick={() => onCancel()}>
        {t(readOnly ? 'relation_managers.close' : 'actions.cancel')}
    </Button>
{/snippet}

{#snippet submitControls(label: string | undefined = submit)}
    {#if !readOnly}
        <!-- The form has one submit button, the last, for the Enter key presses the first. -->
        {#if !record && resource.table.createAnother === true}
            <Button type="button" variant="outline" disabled={processing.current || loading} onclick={() => save(true)}>
                {t('resources.form.create_another')}
            </Button>
        {/if}
        <SaveButtons
            buttons={offered.current}
            sent={processing.current ? pressed : undefined}
            disabled={processing.current || loading}
            onPress={saveWith}
        />
        <SubmitButton pending={processing.current && pressed === undefined} disabled={processing.current || loading}>
            {label ?? t(record ? 'resources.form.save' : 'resources.form.create')}
        </SubmitButton>
    {/if}
{/snippet}

<form
    class="contents"
    novalidate
    onsubmit={(event) => {
        event.preventDefault();
        save();
    }}
>
    <FieldGroup class={body} aria-busy={loading || undefined}>
        {#if loading}
            <span class="sr-only">{t('actions.modal.loading', { label: title })}</span>
            <FormSkeleton components={form.components} {operation} columns={form.columns} />
        {:else}
            <FileProps value={null}>
                <FormRenderer
                    {store}
                    resourceUrl={managerUrl}
                    {optionLabels}
                    columns={form.columns}
                    recordKey={record ? recordKey(resource, record) : undefined}
                    {files}
                />
            </FileProps>
        {/if}
    </FieldGroup>
    <Footer class={footerClass}>
        {#if wizard}
            <div class={MODAL_FOOTER} bind:this={wizardFooter}></div>
        {:else}
            {@render cancelButton()}{@render submitControls()}
        {/if}
    </Footer>
    {#if conflicts.current.length > 0}
        <Suspense>
            <ConflictDialog
                conflicts={conflicts.current}
                onResolve={store.resolveConflicts}
                onDismiss={store.dismissConflicts}
            />
        </Suspense>
    {/if}
</form>
