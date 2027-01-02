<script module lang="ts">
    import { breadcrumbItems, type PagesShowProps, type SharedProps, hasWizard } from '@halogenhq/core';
    import { formPageWidth, formWidth } from '@halogenhq/core/page-cards';
    import { chunks as controls } from '@/components/form/form-chunks';
    import PageActions from '@/components/page-actions.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';
    import type { PageLayout } from '@/types';

    const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.svelte'), 'ConflictDialog');
    const AiAccess = lazyPart(controls.AiAccess, 'AiAccess');
    const TableWidget = lazyPart(chunks.tableWidget, 'TableWidget');
    const MultiFactorAuthentication = lazyPart(chunks.multiFactorAuthentication, 'MultiFactorAuthentication');
    const Devices = lazyPart(chunks.devices, 'Devices');
    const DiscussionMail = lazyPart(chunks.discussionMail, 'DiscussionMail');
    const AccountDeletion = lazyPart(chunks.accountDeletion, 'AccountDeletion');

    export const layout = ({
        page,
        breadcrumbs,
        discussion,
        isProfile,
        aiAccess,
        table,
        headerWidgets,
        footerWidgets,
        subNavigation,
    }: PagesShowProps & SharedProps): PageLayout => [
        AppLayout,
        {
            title: page.title,
            description: page.subheading ?? undefined,
            breadcrumbs: breadcrumbItems(breadcrumbs),
            actions: page.headerActions?.length || discussion ? actions : undefined,
            maxContentWidth: page.maxContentWidth,
            formWidth: formPageWidth(page.form, page.submit ? 'edit' : 'view', [
                isProfile,
                aiAccess,
                table,
                headerWidgets,
                footerWidgets,
                subNavigation,
            ]),
        },
    ];
</script>

<script lang="ts">
    import { isBuiltin, type FormEndpoint, type Operation } from '@halogenhq/core';
    import { hasSections, linkedHeadings, sectionHeadings } from '@halogenhq/core/form-layout';
    import { cardsWidth, hasTitlesBeside, isOneCard } from '@halogenhq/core/page-cards';
    import LockIcon from '@lucide/svelte/icons/lock';
    import { setContext } from 'svelte';
    import FileProps from '@/components/files/file-props.svelte';
    import { FORM_FILES } from '@/components/files/file-refresh';
    import FormActionsBar from '@/components/form/form-actions-bar.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import FormStatus from '@/components/form/form-status.svelte';
    import TableOfContents from '@/components/layouts/table-of-contents.svelte';
    import { WIZARD_ACTIONS } from '@/components/layouts/wizard-actions';
    import { sectionId } from '@/components/fields/section.svelte';
    import FormCard from '@/components/patterns/form-card.svelte';
    import { ASIDE_COLUMN, InCard, Section } from '@/components/patterns/section';
    import { RenderHook } from '@/components/render-hook';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import SubmitButton from '@/components/submit-button.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Alert, AlertDescription } from '@/components/ui/alert';
    import { FieldGroup } from '@/components/ui/field';
    import { Skeleton } from '@/components/ui/skeleton';
    import { UpdatePasswordForm } from '@/components/update-password-form';
    import { Widgets } from '@/components/widgets/widget';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useFormStatus } from '@/lib/use-form-status.svelte';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';
    import { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';

    // A schema page's form edits the mounted data, or starts from its fields' defaults, and submits to the page's own
    // URL. A page without a submit handler shows its form read-only, as does one that the user may not submit, under the
    // reason. The table's query lives under `table` in the address, and its visits reload it alone. A record page's slug
    // is its path under its record.
    let {
        page,
        record,
        fileUrls,
        downloadUrls,
        fileDetails,
        entryUrls,
        optionLabels,
        formActions,
        isProfile,
        withoutPasswordLogin,
        multiFactorAuthentication,
        devices,
        discussionMail,
        accountDeletion,
        aiAccess,
        table,
        headerWidgets,
        footerWidgets,
        subNavigation,
    }: PagesShowProps = $props();
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const url = $derived(`${panel.current.path}/${page.slug}`);
    const operation = $derived<Operation>(!page.submit ? 'view' : record ? 'edit' : 'create');
    const endpoint = $derived<FormEndpoint | undefined>(page.submit ? { method: 'patch', url } : undefined);
    const components = $derived(page.form.components.filter((component) => component.component !== 'AiAccess'));
    const hasAiAccess = $derived(components.length < page.form.components.length);
    const store = useFormStore(() => ({
        components,
        operation,
        record: record ?? undefined,
        entryStatesOn: operation,
        endpoint,
        // A page authorizes its form's live fields and actions as its submit, which reads the form's state alone.
        live: page.submit ? { url: `${url}/form-state` } : undefined,
        actions: { url: `${url}/form-actions`, states: formActions },
    }));
    const status = useFormStatus(store);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    useUnsavedChanges(() => !!endpoint && status.isDirty.current);

    const wizard = $derived(hasWizard(components));
    const hasAside = $derived(
        components.some((component) => isBuiltin(component) && component.component === 'Section' && component.aside),
    );
    // A profile's form shares the page with the panel's own, so it is one card that holds its button, in the column of the
    // cards under it, with its sections' titles beside it as theirs. Any other form of one card is a card too, whose
    // button a phone's bar holds instead.
    const phone = useIsBelow(() => 'sm');
    const hasFormCard = $derived(!!endpoint && !wizard && (isProfile || isOneCard(page.form, operation)));
    const titlesBeside = $derived(isProfile && hasTitlesBeside(components, operation));
    const hasFooter = $derived(hasFormCard && (isProfile || !phone.current));
    // Beside the panel's own sections, which have a title each.
    const details = $derived(
        isProfile && hasFormCard && components.length > 0 && !hasSections(components, operation)
            ? t('auth.profile.details')
            : undefined,
    );

    // The links to the profile's sections, the form's and then the panel's own.
    const formHeadings = useFormSelector(store, (form) => sectionHeadings(form.components, store, form.operation));
    const headings = $derived(
        linkedHeadings([
            details,
            ...formHeadings.current,
            !withoutPasswordLogin && t('auth.profile.password.title'),
            multiFactorAuthentication && t('auth.multi_factor.title'),
            devices && t('auth.devices.title'),
            discussionMail && t('auth.discussion_mail.title'),
            hasAiAccess && aiAccess && t('ai.title'),
            accountDeletion && t('auth.account_deletion.title'),
        ]),
    );

    let save: HTMLElement | null = null;
    function holdSave(button: HTMLElement) {
        save = button;
        return () => (save = null);
    }
    function retry() {
        // The button goes with the failure.
        save?.focus();
        store.retry();
    }
    function submit(event: SubmitEvent) {
        event.preventDefault();
        if (!endpoint) return;
        store.submit(endpoint.method, endpoint.url, { preserveScroll: true, onNetworkError: () => false });
    }
    setContext(WIZARD_ACTIONS, { submit: saveButton, cancel: statusLine });
</script>

{#snippet actions()}<PageActions />{/snippet}

{#snippet saveButton(label?: string)}
    {#if endpoint}
        <SubmitButton {@attach holdSave} size={hasFooter ? 'default' : 'lg'} pending={status.saving.current}>
            {label ?? page.submitLabel ?? t('resources.form.save')}
        </SubmitButton>
    {/if}
{/snippet}

{#snippet statusLine()}
    {#if endpoint}
        <FormStatus
            saving={status.saving.current}
            failure={status.failure.current}
            errors={status.errors.current}
            isDirty={status.isDirty.current}
            saved={status.saved.current}
            onRetry={retry}
        />
    {/if}
{/snippet}

{#snippet footer()}{@render saveButton()}{@render statusLine()}{/snippet}

{#snippet fields()}
    <FileProps value={FORM_FILES}>
        <FormRenderer
            {store}
            resourceUrl={url}
            {entryUrls}
            optionLabels={optionLabels ?? undefined}
            columns={page.form.columns}
            files={{
                target: { page: page.slug },
                urls: fileUrls,
                downloadUrls,
                details: fileDetails,
                person: isProfile ? auth.current.user?.name : undefined,
            }}
            tableOfContents={page.form.tableOfContents && !isProfile}
            fillsPage
        />
    </FileProps>
{/snippet}

<SubNavigation items={subNavigation}>
    <div class={cn('flex flex-col', isProfile ? 'gap-5' : 'gap-3 sm:gap-5')}>
        <RenderHook hook="pageHeaderWidgetsBefore" />
        <Widgets widgets={headerWidgets} />
        <RenderHook hook="pageHeaderWidgetsAfter" />
        {#if isProfile}<TableOfContents isLine {headings} />{/if}
        {#if components.length > 0}
            <form novalidate onsubmit={submit} class={formWidth(page.form)}>
                <FieldGroup>
                    {#if page.submitDenial}
                        <Alert role="note">
                            <LockIcon aria-hidden="true" />
                            <AlertDescription>{page.submitDenial}</AlertDescription>
                        </Alert>
                    {/if}
                    <RenderHook hook="formStart" />
                    {#if details}
                        <Section id={sectionId(details)} aside title={details} {footer}>
                            <InCard value children={fields} />
                        </Section>
                    {:else if hasFormCard}
                        <div class={cn(isProfile ? !titlesBeside && ASIDE_COLUMN : cardsWidth(components, operation))}>
                            <FormCard footer={hasFooter ? footer : undefined} {titlesBeside}>
                                {@render fields()}
                            </FormCard>
                        </div>
                    {:else}
                        {@render fields()}
                    {/if}
                    <RenderHook hook="formEnd" />
                    {#if endpoint && !hasFooter && !wizard}
                        <FormActionsBar sticky class={cn(cardsWidth(components, operation), hasAside && ASIDE_COLUMN)}>
                            {@render saveButton()}
                            {@render statusLine()}
                        </FormActionsBar>
                    {/if}
                </FieldGroup>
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
        {/if}
        {#if isProfile && !withoutPasswordLogin}<UpdatePasswordForm />{/if}
        {#if multiFactorAuthentication}
            <Suspense><MultiFactorAuthentication state={multiFactorAuthentication} aside={isProfile} /></Suspense>
        {/if}
        {#if devices}
            <Suspense><Devices state={devices} /></Suspense>
        {/if}
        {#if discussionMail}
            <Suspense><DiscussionMail state={discussionMail} /></Suspense>
        {/if}
        {#if hasAiAccess}
            <Suspense><AiAccess /></Suspense>
        {/if}
        {#if accountDeletion}
            <Suspense><AccountDeletion state={accountDeletion} /></Suspense>
        {/if}
        <!-- What follows the table shows with it, so that nothing moves as the table takes its placeholder. -->
        <Suspense>
            {#snippet fallback()}
                <div role="status" aria-label={t('table.loading', { label: table?.resource.pluralModelLabel ?? '' })}>
                    <Skeleton class="h-48" />
                </div>
            {/snippet}
            {#snippet children(isWaiting)}
                {#if table}<TableWidget data={table} name="table" prop="table" />{/if}
                {#if !isWaiting}
                    <Suspense>
                        <RenderHook hook="pageFooterWidgetsBefore" />
                        <Widgets widgets={footerWidgets} />
                        <RenderHook hook="pageFooterWidgetsAfter" />
                    </Suspense>
                {/if}
            {/snippet}
        </Suspense>
    </div>
</SubNavigation>
