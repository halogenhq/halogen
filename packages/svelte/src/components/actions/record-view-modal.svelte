<script lang="ts">
    import { modalWidth, recordTitle, type RecordView as View } from '@halogenhq/core';
    import { recordHeading } from '@/components/actions/builtin-actions';
    import type { ViewModalProps } from '@/components/actions/view-modal.svelte';
    import {
        DIALOG_BODY,
        ResponsiveDialog,
        ResponsiveDialogContent,
        SHEET_BODY,
    } from '@/components/patterns/responsive-dialog';
    import SheetContent from '@/components/patterns/sheet.svelte';
    import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Sheet, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import RecordViewBody from './record-view-body.svelte';

    // A dialog from `sm` up and a bottom sheet below it, or the action's slide-over.
    let {
        view,
        record,
        action,
        open = $bindable(),
        finalFocus,
        onClosed,
    }: Omit<ViewModalProps, 'resourceUrl' | 'recordKey'> & {
        // Without it, the record is still loading.
        view?: View;
    } = $props();
    const t = useTranslator();

    let title: HTMLElement | null = null;
    function holdTitle(element: HTMLElement) {
        title = element;
        return () => (title = null);
    }
    const initialFocus = () => title;
    const heading = $derived.by(() => {
        const title = view ? recordTitle(view.resource, view.record) : record;
        return (
            (action && recordHeading(action, t, title)) ??
            (title === undefined ? t('resources.pages.view.breadcrumb') : t('resources.pages.view.title', { title }))
        );
    });
    const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');

    function completed(next: boolean) {
        if (!next) onClosed();
    }
</script>

{#if action?.slideOver}
    <Sheet bind:open onOpenChangeComplete={completed}>
        <SheetContent
            side={sideOf()}
            class={cn('@container', modalWidth(action.modalWidth, 'md'))}
            {initialFocus}
            {finalFocus}
        >
            <SheetHeader class="pe-12">
                <SheetTitle tabindex={-1} class="outline-none" {@attach holdTitle}>{heading}</SheetTitle>
                {#if action.modalDescription}<SheetDescription>{action.modalDescription}</SheetDescription>{/if}
            </SheetHeader>
            <RecordViewBody {view} {heading} class={SHEET_BODY} />
        </SheetContent>
    </Sheet>
{:else}
    <ResponsiveDialog bind:open onOpenChangeComplete={completed}>
        <ResponsiveDialogContent
            class={cn('@container', modalWidth(action?.modalWidth, '2xl'))}
            {initialFocus}
            {finalFocus}
        >
            <DialogHeader class="pe-8">
                <DialogTitle tabindex={-1} class="leading-snug outline-none" {@attach holdTitle}>{heading}</DialogTitle>
                {#if action?.modalDescription}<DialogDescription>{action.modalDescription}</DialogDescription>{/if}
            </DialogHeader>
            <RecordViewBody {view} {heading} class={DIALOG_BODY} />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
{/if}
