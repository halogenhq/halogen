<script module lang="ts">
    import { shownFields, type Component, type UploadTarget } from '@halogenhq/core';
    import type { UploadOwner } from '@/components/actions/action-runner';

    const NONE: Component[] = [];

    // What the modal's file fields upload for: the action of its owner, on the record that it runs on.
    function uploadTarget(owner: UploadOwner, action: string, key: string | undefined): UploadTarget {
        if ('page' in owner) return { page: owner.page, action };
        return { resource: owner.resource, action, ...(key !== undefined && { record: key }) };
    }

    function filled(components: Component[], fill: Record<string, unknown>): Record<string, unknown> {
        return Object.fromEntries(
            shownFields(components, 'create').map((field) => [
                field.name,
                field.name in fill ? fill[field.name] : field.default,
            ]),
        );
    }
</script>

<script lang="ts">
    import {
        colorClass,
        failed,
        resetFailedParts,
        resourceCacheTag,
        type Action,
        type FormStore,
        type FormValues,
    } from '@halogenhq/core';
    import { actionLabel } from '@halogenhq/core/action-items';
    import { runBody, runUrl } from '@halogenhq/core/action-run';
    import { onMount, setContext, type Component as SvelteComponent, type Snippet } from 'svelte';
    import { ActionModal, type ModalProps } from '@/components/actions/action-modal';
    import { alignmentOf, optimistically } from '@/components/actions/action-modal-header';
    import { ActionIcon } from '@/components/actions/builtin-actions';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';
    import { hasWizard, MODAL_FOOTER, WIZARD_ACTIONS, type WizardActions } from '@/components/layouts/wizard-actions';
    import { Button } from '@/components/patterns/button';
    import { Toolbar } from '@/components/patterns/toolbar';
    import { RenderHook } from '@/components/render-hook';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { FieldGroup } from '@/components/ui/field';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import { provideHostForm } from '@/lib/use-form-context';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';
    import { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';
    import FooterAction from './footer-action.svelte';
    import FormSkeleton from './form-skeleton.svelte';

    // The form of the modal of `form-modal.svelte`. A footer action opens its modal over this one from this modal's
    // input, which Precognition validates first, and runs in its place: once it has run, both close.
    let {
        action,
        url,
        name,
        resourceUrl,
        slug,
        uploads,
        options,
        loaded,
        heading,
        submit,
        body,
        footer: Footer,
        footerClass,
        stacks = false,
        onDone,
        onClose,
        onShown,
    }: Omit<ModalProps, 'open' | 'onClosed' | 'finalFocus'> & {
        heading: string;
        submit: string;
        // The classes of the part that scrolls.
        body: string;
        footer: SvelteComponent<{ class?: string; children?: Snippet }>;
        footerClass?: string;
        // As a bottom sheet's footer wraps them, rather than in one row.
        stacks?: boolean;
        // The run closes the modal without asking.
        onDone: () => void;
        // The user's own, which asks first when the form has changed.
        onClose: () => void;
        // Once the form shows, after the record that the modal loads has arrived.
        onShown: (store: FormStore, submitButton: HTMLElement | null) => void;
    } = $props();

    const t = useTranslator();
    const components = $derived(action.schema ?? NONE);
    const record = $derived.by(() => {
        const fill = loaded.modal?.fill;
        return fill ? filled(components, fill) : undefined;
    });
    const store = useFormStore(() => ({
        components,
        operation: 'create',
        record,
        endpoint: {
            method: 'post',
            url,
            ...((options.selection || options.input) && {
                wrap: (input: FormValues) => runBody(options.selection, { ...input, ...options.input }),
            }),
        },
        live: { url: `${url}/form-state` },
        runs: action,
        signal: loaded.signal,
    }));
    provideHostForm(store);
    const processing = useFormSelector(store, (form) => form.processing);
    const busy = useFormSelector(store, (form) => form.processing || form.validating);
    const isDirty = useFormSelector(store, (form) => form.isDirty);
    useUnsavedChanges(() => isDirty.current);
    const target = $derived(uploads && uploadTarget(uploads, name, options.key));

    let submitElement: HTMLElement | null = null;
    // The modal asks before it closes by the form as it is then, not as it was last drawn.
    export const formStore = () => store;
    export const submitButton = () => submitElement;
    onMount(() => {
        if (!loaded.loading) onShown(store, submitElement);
    });

    function holdSubmit(element: HTMLElement) {
        submitElement = element;
        return () => {
            if (submitElement === element) submitElement = null;
        };
    }

    const succeeded = () => {
        onDone();
        options.onSuccess?.();
    };

    function send(event: SubmitEvent) {
        event.preventDefault();
        if (loaded.loading) return;
        if (options.optimistic) return optimistically({ action, url, slug, options, loaded }, onDone, t);
        store.submit(
            'post',
            runUrl(url, options.version),
            {
                ...(options.only && { only: options.only }),
                preserveScroll: true,
                invalidateCacheTags: resourceCacheTag(slug),
                onSuccess: (page) => {
                    if (!failed(page)) succeeded();
                },
            },
            (input) => runBody(options.selection, { ...input, ...options.input }),
        );
    }

    // Each opening draws the modal anew, also where the last one's code didn't load, which left it open.
    let stacked = $state.raw<{ action: Action; input: FormValues; trigger: HTMLElement }>();
    let stackedOpen = $state(false);

    function openFooter(footerAction: Action, trigger: HTMLElement) {
        const denial = loaded.modal?.footerActions?.[footerAction.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        const { fields, submitted: input } = store.getSnapshot();
        const opened = () => {
            resetFailedParts();
            stacked = { action: footerAction, input, trigger };
            stackedOpen = true;
        };
        if (fields.length === 0) return opened();
        store.validate(
            fields.map((field) => field.name),
            opened,
        );
    }

    const stackedFocus = () => (stacked?.trigger.isConnected ? stacked.trigger : null);

    // A record's modal says what each footer action is on the record: one without a state is hidden, a disabled one
    // tells why, and a denied one toasts its denial. Any other modal shows them all, and the server authorizes each run.
    const footerActions = $derived.by(() => {
        const states = loaded.modal?.footerActions;
        return (action.extraFooterActions ?? []).filter((footerAction) => !states || states[footerAction.name]);
    });
    function disabledReason(footerAction: Action) {
        const state = loaded.modal?.footerActions?.[footerAction.name];
        return state?.disabled ? (state.tooltip ?? footerAction.tooltip ?? '') : undefined;
    }

    // A wizard draws the footer's buttons itself, in the modal's footer, and may name its submit button.
    const isWizard = $derived(hasWizard(components));
    let wizardFooter = $state.raw<HTMLElement | null>(null);
    setContext<WizardActions>(WIZARD_ACTIONS, {
        submit: footerControls,
        cancel: cancelButton,
        local: true,
        get footer() {
            return wizardFooter;
        },
    });

    // The row under a modal without a wizard keeps Cancel longest, then the footer actions, and always the action's own.
    const items = $derived<{ key: string; action?: Action }[]>([
        { key: 'cancel' },
        ...footerActions.map((footerAction) => ({ key: footerAction.name, action: footerAction })),
    ]);
</script>

{#snippet cancelButton()}
    <Button type="button" variant="outline" disabled={processing.current} onclick={() => onClose()}>
        {t('actions.cancel')}
    </Button>
{/snippet}

{#snippet submitControl(label?: string)}
    <SubmitButton
        class={action.color ? colorClass(action.color, 'solid') : undefined}
        pending={processing.current}
        disabled={busy.current || loaded.loading}
        {@attach holdSubmit}
    >
        {label ?? submit}
    </SubmitButton>
{/snippet}

{#snippet footerControl(footerAction: Action)}
    <FooterAction
        action={footerAction}
        disabled={busy.current || loaded.loading}
        reason={disabledReason(footerAction)}
        onRun={(trigger) => openFooter(footerAction, trigger)}
    />
{/snippet}

{#snippet footerControls(label?: string)}
    {#each footerActions as each (each.name)}{@render footerControl(each)}{/each}
    {@render submitControl(label)}
{/snippet}

{#snippet primary()}{@render submitControl(isWizard ? t('forms.wizard.next') : undefined)}{/snippet}

<form class="contents" novalidate onsubmit={send}>
    <FieldGroup class={body} aria-busy={loaded.loading || undefined}>
        <RenderHook hook="actionModalContentBefore" />
        {#if loaded.loading}
            <span class="sr-only">{t('actions.modal.loading', { label: heading })}</span>
            {#if action.modalContent}
                <FormSkeleton
                    components={action.modalContent.components}
                    columns={action.modalContent.columns}
                    operation="view"
                />
            {/if}
            {#if components.length > 0}<FormSkeleton {components} operation="create" />{/if}
        {/if}
        {#if action.modalContent && loaded.modal?.content}
            <InfolistRenderer
                infolist={action.modalContent}
                record={loaded.modal.content.values}
                entryUrls={loaded.modal.content.urls}
            />
        {/if}
        {#if !loaded.loading}
            <FormRenderer
                {store}
                {resourceUrl}
                optionsUrl={url}
                optionLabels={loaded.modal?.optionLabels}
                columns={{}}
                files={target && { target }}
            />
        {/if}
        <RenderHook hook="actionModalContentAfter" />
    </FieldGroup>
    <Footer class={footerClass}>
        {#if isWizard && !loaded.loading}
            <div bind:this={wizardFooter} class={MODAL_FOOTER}></div>
        {:else if stacks}
            {@render cancelButton()}
            {#each footerActions as each (each.name)}{@render footerControl(each)}{/each}
            {@render primary()}
        {:else}
            <Toolbar {items} class={cn('w-full', alignmentOf(action).footer)} {primary}>
                {#snippet control(item)}
                    {#if item.action}{@render footerControl(item.action)}{:else}{@render cancelButton()}{/if}
                {/snippet}
                {#snippet menuItem(item)}
                    {#if item.action}
                        {@const footerAction = item.action}
                        <DropdownMenuItem
                            disabled={busy.current || loaded.loading || disabledReason(footerAction) !== undefined}
                            onclick={(event: MouseEvent) =>
                                openFooter(footerAction, event.currentTarget as HTMLElement)}
                        >
                            <ActionIcon action={footerAction} />{actionLabel(footerAction, t)}
                        </DropdownMenuItem>
                    {:else}
                        <DropdownMenuItem disabled={processing.current} onclick={() => onClose()}>
                            {t('actions.cancel')}
                        </DropdownMenuItem>
                    {/if}
                {/snippet}
            </Toolbar>
        {/if}
    </Footer>
</form>
{#if stacked}
    {#key stacked}
        <ActionModal
            bind:open={stackedOpen}
            action={stacked.action}
            url={`${url}.${encodeURIComponent(stacked.action.name)}`}
            name={`${name}.${stacked.action.name}`}
            {resourceUrl}
            {slug}
            {uploads}
            options={{ only: options.only, key: options.key, onSuccess: succeeded }}
            parentInput={stacked.input}
            finalFocus={stackedFocus}
            onInvalid={(errors) => store.setErrors(errors)}
            onClosed={() => (stacked = undefined)}
        />
    {/key}
{/if}
