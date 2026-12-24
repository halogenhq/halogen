<script module lang="ts">
    const TITLE_LIMIT = 120;
</script>

<script lang="ts">
    import { isBlankText } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';
    import { toastErrors } from '@/lib/writes';

    let { title: current, url, onClose }: { title: string; url: string; onClose: () => void } = $props();

    const t = useTranslator();
    const id = $props.id();
    let open = $state(true);
    let title = $state(untrack(() => current));
    let processing = $state(false);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        if (isBlankText(title) || processing) return;
        router.patch(
            url,
            { title },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => void (processing = true),
                onSuccess: () => void (open = false),
                onError: toastErrors,
                onFinish: () => void (processing = false),
            },
        );
    }
    function change(next: boolean) {
        if (!processing) open = next;
    }
</script>

<ResponsiveDialog bind:open={() => open, change} onOpenChangeComplete={(next) => !next && onClose()}>
    <ResponsiveDialogContent class="sm:max-w-md!">
        <form class="contents" onsubmit={submit}>
            <DialogHeader><DialogTitle>{t('screens.rename')}</DialogTitle></DialogHeader>
            <Field>
                <FieldLabel for={`${id}-title`}>{t('screens.title_label')}</FieldLabel>
                <Input id={`${id}-title`} bind:value={title} maxlength={TITLE_LIMIT} required autocomplete="off" />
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
