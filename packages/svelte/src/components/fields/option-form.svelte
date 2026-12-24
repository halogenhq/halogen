<script lang="ts">
    import { modalWidth, type OptionForm, type SelectOption } from '@halogenhq/core';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Skeleton } from '@/components/ui/skeleton';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import OptionFormBody from './option-form-body.svelte';

    // The related resource's form, loaded from the select's option-form endpoint, on a store of its own. A save writes
    // the record through the related resource and comes back with its errors in their own bag, or with the saved record's
    // option flashed as `option`, which `onSaved` takes as the modal closes.
    let {
        url,
        title,
        draft,
        onSaved,
        onClosed,
    }: {
        // The select's endpoint, with the chosen record's key for an edit.
        url: string;
        // The modal's title until its form loads.
        title: string;
        // What a create starts with, of the fields the form has, such as the name the user searched for.
        draft?: Record<string, string>;
        onSaved: (option: SelectOption) => void;
        // Once the modal's closing animation has ended.
        onClosed: () => void;
    } = $props();
    const t = useTranslator();
    const id = $props.id();
    let open = $state(true);
    let busy = $state(false);
    const form = useJson<OptionForm>(() => url);
    const heading = () => document.getElementById(id);
</script>

<!-- A dialog renders in place, so the page's form would hold this one's form: the body holds it instead. -->
<ResponsiveDialog
    container={body}
    bind:open={() => open, (next) => busy || (open = next === true)}
    onOpenChangeComplete={(next) => next || onClosed()}
>
    <ResponsiveDialogContent class={cn('@container', modalWidth(null, '2xl'))} initialFocus={heading}>
        <DialogHeader class="pe-8">
            <DialogTitle {id} tabindex={-1} class="outline-none">{form.data?.heading ?? title}</DialogTitle>
        </DialogHeader>
        {#if form.data}
            <OptionFormBody
                form={form.data}
                {url}
                {draft}
                {heading}
                bind:busy
                onSaved={(option) => {
                    onSaved(option);
                    open = false;
                }}
                onCancel={() => (open = false)}
            />
        {:else if form.error}
            <p role="alert" class="text-sm text-destructive">{t('forms.fields.select.option_form_failed')}</p>
        {:else}
            <Skeleton class="h-24 w-full" />
        {/if}
    </ResponsiveDialogContent>
</ResponsiveDialog>
