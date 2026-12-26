<script lang="ts">
    import { focusFirstEmpty, modalWidth, recordTitle } from '@halogenhq/core';
    import { recordHeading } from '@halogenhq/core/action-items';
    import { untrack } from 'svelte';
    import DiscardDialog from '@/components/actions/discard-dialog.svelte';
    import RecordViewBody from '@/components/actions/record-view-body.svelte';
    import {
        DIALOG_BODY,
        PHONE_FOOTER,
        ResponsiveDialog,
        ResponsiveDialogContent,
        SHEET_BODY,
    } from '@/components/patterns/responsive-dialog';
    import { Button } from '@/components/patterns/button';
    import SheetContent from '@/components/patterns/sheet.svelte';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import ManagerForm from './manager-form.svelte';
    import type { ManagerModalProps } from './props';

    // The modal stays open with the fields' errors when the save fails, and a save that another overtook asks which values
    // to keep, as the edit page does.
    let { action, readOnly = false, view, finalFocus, onClosed, ...props }: ManagerModalProps = $props();

    const t = useTranslator();
    const panel = usePanel();
    let form = $state.raw<ReturnType<typeof ManagerForm>>();
    let heading: HTMLElement | null = null;
    function holdHeading(element: HTMLElement) {
        heading = element;
        return () => (heading = null);
    }
    let isOpen = $state(true);
    let asking = $state(false);
    // Each "Create and add another" starts the form over in the same modal.
    let round = $state(0);
    // A form that failed to load keeps its skeleton as the modal closes.
    const loading = $derived(props.status !== undefined);
    const showsEntries = $derived(
        view !== undefined || (readOnly && loading && props.resource.form.components.length === 0),
    );
    const title = $derived.by(() => {
        const { resource, record } = props;
        const name = view ? recordTitle(view.resource, view.record) : record && recordTitle(resource, record);
        return (
            (action && recordHeading(action, t, name, resource.modelLabel)) ??
            (name === undefined
                ? t('resources.pages.create.title', { label: resource.modelLabel })
                : t(readOnly ? 'resources.pages.view.title' : 'resources.pages.edit.title', { title: name }))
        );
    });

    // The focus waits on the heading for the record, then goes to the first empty field. The buttons that waited leave with
    // the focus that one of them held.
    let waited = untrack(() => loading);
    $effect(() => {
        const has = waited && !loading;
        waited = loading;
        if (!has) return;
        untrack(() => {
            const { activeElement } = document;
            if (activeElement !== heading && activeElement !== document.body) return;
            if (readOnly || !focusFirstEmpty(form?.formStore() ?? null)) heading?.focus();
        });
    });

    // The modal stays open while a save runs.
    function change(next: boolean) {
        const now = form?.formStore().getSnapshot();
        if (now?.processing) return;
        if (!next && !panel.current.withoutUnsavedChangesAlerts && now?.isDirty) asking = true;
        else isOpen = next;
    }
    function discard() {
        asking = false;
        isOpen = false;
    }

    const settle = (next: boolean) => {
        if (!next) onClosed();
    };
    const content = $derived({
        ...props,
        title,
        readOnly: readOnly || props.lockedForm !== undefined,
        submit: action?.modalSubmitActionLabel,
        onSaved: (another: boolean) => {
            if (another) round += 1;
            else isOpen = false;
        },
        onCancel: () => change(false),
    });
    const isShown = $derived(isOpen && props.status !== 'failed');
    const initialFocus = $derived(loading ? () => heading : undefined);
    const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');
</script>

{#snippet closeButton()}
    <Button type="button" variant="outline" onclick={() => change(false)}>{t('relation_managers.close')}</Button>
{/snippet}

{#if action?.slideOver}
    <Sheet bind:open={() => isShown, change} onOpenChangeComplete={settle}>
        <SheetContent
            class={cn(showsEntries && '@container', modalWidth(action.modalWidth, 'md'))}
            side={sideOf()}
            {initialFocus}
            {finalFocus}
        >
            <SheetHeader class="pe-12">
                <SheetTitle class="outline-none" {@attach holdHeading} tabindex={-1}>{title}</SheetTitle>
                {#if action.modalDescription}
                    <SheetDescription>{action.modalDescription}</SheetDescription>
                {/if}
            </SheetHeader>
            {#if showsEntries}
                <RecordViewBody {view} heading={title} class={SHEET_BODY} />
                <SheetFooter class="flex-col-reverse sm:flex-row sm:flex-wrap sm:justify-end">
                    {@render closeButton()}
                </SheetFooter>
            {:else}
                {#key loading ? 'loading' : round}
                    <ManagerForm
                        bind:this={form}
                        {...content}
                        body={SHEET_BODY}
                        footer={SheetFooter}
                        footerClass="flex-col-reverse sm:flex-row sm:flex-wrap sm:justify-end"
                    />
                {/key}
            {/if}
            <DiscardDialog open={asking} onKeep={() => (asking = false)} onDiscard={discard} />
        </SheetContent>
    </Sheet>
{:else}
    <ResponsiveDialog bind:open={() => isShown, change} onOpenChangeComplete={settle}>
        <ResponsiveDialogContent
            class={cn(
                showsEntries && '@container',
                modalWidth(action?.modalWidth ?? props.resource.form.maxWidth, '2xl'),
            )}
            {initialFocus}
            {finalFocus}
        >
            <DialogHeader class="pe-8">
                <DialogTitle class="leading-snug outline-none" {@attach holdHeading} tabindex={-1}>
                    {title}
                </DialogTitle>
                {#if action?.modalDescription}
                    <DialogDescription>{action.modalDescription}</DialogDescription>
                {/if}
            </DialogHeader>
            {#if showsEntries}
                <RecordViewBody {view} heading={title} class={DIALOG_BODY} />
                <DialogFooter class={PHONE_FOOTER}>{@render closeButton()}</DialogFooter>
            {:else}
                {#key loading ? 'loading' : round}
                    <ManagerForm
                        bind:this={form}
                        {...content}
                        body={DIALOG_BODY}
                        footer={DialogFooter}
                        footerClass={PHONE_FOOTER}
                    />
                {/key}
            {/if}
            <DiscardDialog open={asking} onKeep={() => (asking = false)} onDiscard={discard} />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
{/if}
