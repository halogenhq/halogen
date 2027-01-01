<script lang="ts">
    import { focusFirstEmpty, modalWidth, shownFields, type FormStore } from '@halogenhq/core';
    import { modalText, alignmentOf } from '@halogenhq/core/action-items';
    import { untrack } from 'svelte';
    import type { ModalProps } from '@/components/actions/action-modal';
    import { DescriptionSkeleton, ModalIcon } from '@/components/actions/action-modal-header';
    import {
        DIALOG_BODY,
        PHONE_FOOTER,
        ResponsiveDialog,
        ResponsiveDialogContent,
        SHEET_BODY,
    } from '@/components/patterns/responsive-dialog';
    import SheetContent from '@/components/patterns/sheet.svelte';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import DiscardDialog from './discard-dialog.svelte';
    import FormModalForm from './form-modal-form.svelte';

    // The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a
    // field asks for it; a modal without a field to fill confirms as a confirmation does.
    let { open = $bindable(), finalFocus, onClosed, ...props }: ModalProps = $props();
    const t = useTranslator();
    const panel = usePanel();
    const narrow = useIsBelow(() => 'sm');
    let form = $state.raw<FormModalForm>();
    let heading: HTMLElement | null = null;
    let asking = $state(false);
    const { action, loaded } = $derived(props);
    const text = $derived(modalText(action, props.options, t, loaded.modal));
    const waits = $derived(action.recordModal === true && loaded.loading);
    const alignment = $derived(alignmentOf(action));
    const fields = $derived(shownFields(action.schema ?? [], 'create'));
    const confirms = $derived(fields.length === 0 && action.color !== 'danger');

    function holdHeading(element: HTMLElement) {
        heading = element;
        return () => (heading = null);
    }
    const submitButton = () => form?.submitButton() ?? null;
    function initialFocus() {
        const autofocus = fields.find((field) => field.autofocus)?.name;
        return (
            (autofocus ? document.getElementById(autofocus) : null) ??
            (confirms && !loaded.loading ? submitButton() : null) ??
            heading
        );
    }

    // A modal that loads the record opens on its heading, and moves on once the record is there, unless the user did.
    // The form that arrives takes the place of the one that waited, with the button that held the focus.
    const waited = untrack(() => loaded.loading);
    function focusLoaded(store: FormStore, submit: HTMLElement | null) {
        if (!waited) return;
        const { activeElement } = document;
        if (activeElement !== heading && activeElement !== document.body) return;
        if (confirms) submit?.focus();
        else if (!focusFirstEmpty(store)) heading?.focus();
    }

    function change(next: boolean) {
        const isDirty = form?.formStore().getSnapshot().isDirty;
        if (!next && !panel.current.withoutUnsavedChangesAlerts && isDirty) asking = true;
        else open = next;
    }

    function discard() {
        asking = false;
        open = false;
    }

    const root = $derived({
        onOpenChangeComplete: (next: boolean) => {
            if (!next) onClosed();
        },
        closeOnOutsidePress: action.withoutClosingByClickingAway !== true,
        // A dialog renders in place, so the page's form would hold a form action's: the body holds it instead.
        ...(props.options.form && { container: body }),
    });
    const content = $derived({
        ...props,
        heading: text.heading,
        submit: text.submit,
        onShown: focusLoaded,
        onClose: () => change(false),
        onDone: () => (open = false),
    });
    const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');
</script>

{#snippet title()}<ModalIcon {action} />{text.heading}{/snippet}

{#if action.slideOver}
    <Sheet bind:open={() => open, change} {...root}>
        <SheetContent
            side={sideOf()}
            class={cn('@container', modalWidth(action.modalWidth, 'md'))}
            {initialFocus}
            {finalFocus}
        >
            <SheetHeader class={cn('pe-12', alignment.header)}>
                <SheetTitle tabindex={-1} class="leading-snug outline-none" {@attach holdHeading}>
                    {@render title()}
                </SheetTitle>
                {#if text.description}
                    <SheetDescription>{text.description}</SheetDescription>
                {:else if waits}
                    <DescriptionSkeleton />
                {/if}
            </SheetHeader>
            <!-- Its store starts from what the server answers. -->
            {#key loaded.loading}
                <FormModalForm bind:this={form} {...content} body={SHEET_BODY} footer={SheetFooter} />
            {/key}
            <DiscardDialog open={asking} onKeep={() => (asking = false)} onDiscard={discard} />
        </SheetContent>
    </Sheet>
{:else}
    <ResponsiveDialog bind:open={() => open, change} {...root}>
        <ResponsiveDialogContent
            class={cn('@container', modalWidth(action.modalWidth, '2xl'))}
            {initialFocus}
            {finalFocus}
        >
            <DialogHeader class={cn('pe-8', alignment.header)}>
                <DialogTitle tabindex={-1} class="leading-snug outline-none" {@attach holdHeading}>
                    {@render title()}
                </DialogTitle>
                {#if text.description}
                    <DialogDescription>{text.description}</DialogDescription>
                {:else if waits}
                    <DescriptionSkeleton />
                {/if}
            </DialogHeader>
            {#key loaded.loading}
                <FormModalForm
                    bind:this={form}
                    {...content}
                    body={DIALOG_BODY}
                    footer={DialogFooter}
                    footerClass={PHONE_FOOTER}
                    stacks={narrow.current}
                />
            {/key}
            <DiscardDialog open={asking} onKeep={() => (asking = false)} onDiscard={discard} />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
{/if}
