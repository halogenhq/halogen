<script lang="ts">
    import { isBlankText } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';

    let {
        title: current,
        limit,
        onRename,
        onClose,
        finalFocus,
    }: {
        title: string;
        // In characters.
        limit: number;
        // Whether the dialog closes, as it does once the new title is saved.
        onRename: (title: string) => Promise<boolean>;
        onClose: () => void;
        // What takes the focus as the dialog closes, where a menu that closed opened it.
        finalFocus?: () => HTMLElement | null | undefined;
    } = $props();

    const t = useTranslator();
    const id = $props.id();
    let open = $state(true);
    let title = $state(untrack(() => current));
    let processing = $state(false);

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        if (isBlankText(title) || processing) return;
        processing = true;
        const renamed = await onRename(title);
        processing = false;
        if (renamed) open = false;
    }
    function change(next: boolean) {
        if (!processing) open = next;
    }
</script>

<ResponsiveDialog bind:open={() => open, change} onOpenChangeComplete={(next) => !next && onClose()}>
    <ResponsiveDialogContent class="sm:max-w-md!" {finalFocus}>
        <form class="contents" onsubmit={submit}>
            <DialogHeader><DialogTitle>{t('screens.rename')}</DialogTitle></DialogHeader>
            <Field>
                <FieldLabel for={`${id}-title`}>{t('screens.title_label')}</FieldLabel>
                <Input id={`${id}-title`} bind:value={title} maxlength={limit} required autocomplete="off" />
            </Field>
            <DialogFooter>
                <Button type="button" variant="outline" disabled={processing} onclick={() => (open = false)}>
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={processing} disabled={isBlankText(title)}>{t('screens.rename')}</SubmitButton>
            </DialogFooter>
        </form>
    </ResponsiveDialogContent>
</ResponsiveDialog>
