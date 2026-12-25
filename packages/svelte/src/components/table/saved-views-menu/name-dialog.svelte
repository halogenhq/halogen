<script lang="ts">
    import { isBlankText, type SavedViewWrite } from '@halogenhq/core';
    import type { SavedViewErrors, SavedViewNaming } from '@halogenhq/core/table';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import { Checkbox } from '@/components/ui/checkbox';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldContent, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';
    import { useIsVisiting } from '@/lib/writes';

    // As the server validates it.
    const MAX_NAME_LENGTH = 255;

    let {
        naming,
        canShare,
        submit: send,
        onClosed,
    }: {
        naming: SavedViewNaming;
        canShare: boolean;
        submit: (body: SavedViewWrite) => Promise<SavedViewErrors>;
        onClosed: () => void;
    } = $props();

    const t = useTranslator();
    const id = $props.id();
    const visiting = useIsVisiting();
    let open = $state(true);
    let name = $state(untrack(() => (naming.kind === 'save' ? '' : naming.view.name)));
    let isDefault = $state(false);
    let shared = $state(false);
    let errors = $state<Record<string, string>>({});
    let processing = $state(false);
    const renaming = $derived(naming.kind === 'rename');
    const heading = $derived(
        naming.kind === 'save'
            ? t('table.views.dialog.save')
            : t(renaming ? 'table.views.dialog.rename' : 'table.views.dialog.copy', { name: naming.view.name }),
    );

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        if (isBlankText(name) || visiting.current || processing) return;
        processing = true;
        const failed = await send(renaming ? { name } : { name, isDefault, shared: canShare && shared });
        processing = false;
        if (failed) errors = failed;
        else open = false;
    }
</script>

<ResponsiveDialog
    bind:open={
        () => open,
        (next) => {
            if (!processing) open = next;
        }
    }
    onOpenChangeComplete={(next) => !next && onClosed()}
>
    <ResponsiveDialogContent class="sm:max-w-md!">
        <form class="contents" onsubmit={submit}>
            <DialogHeader>
                <DialogTitle>{heading}</DialogTitle>
                {#if !renaming}
                    <DialogDescription>{t('table.views.dialog.description')}</DialogDescription>
                {/if}
            </DialogHeader>
            <FieldGroup>
                <Field data-invalid={!!errors.name || undefined}>
                    <FieldLabel for={`${id}-name`}>{t('table.views.dialog.name')}</FieldLabel>
                    <Input
                        id={`${id}-name`}
                        bind:value={name}
                        maxlength={MAX_NAME_LENGTH}
                        required
                        autocomplete="off"
                        aria-invalid={!!errors.name || undefined}
                    />
                    {#if errors.name}
                        <FieldError>{errors.name}</FieldError>
                    {/if}
                </Field>
                {#if !renaming}
                    <Field class="choice-row" orientation="horizontal">
                        <Checkbox
                            id={`${id}-default`}
                            bind:checked={() => isDefault, (on) => (isDefault = on === true)}
                        />
                        <FieldContent>
                            <FieldLabel class="font-normal" for={`${id}-default`}>
                                {t('table.views.dialog.default')}
                            </FieldLabel>
                        </FieldContent>
                    </Field>
                {/if}
                {#if !renaming && canShare}
                    <Field class="choice-row" orientation="horizontal">
                        <Checkbox id={`${id}-shared`} bind:checked={() => shared, (on) => (shared = on === true)} />
                        <FieldContent>
                            <FieldLabel class="font-normal" for={`${id}-shared`}>
                                {t('table.views.dialog.share')}
                            </FieldLabel>
                        </FieldContent>
                    </Field>
                {/if}
            </FieldGroup>
            <DialogFooter>
                <Button type="button" variant="outline" disabled={processing} onclick={() => (open = false)}>
                    {t('actions.cancel')}
                </Button>
                <SubmitButton pending={processing} disabled={isBlankText(name) || visiting.current}>
                    {t('table.views.dialog.submit')}
                </SubmitButton>
            </DialogFooter>
        </form>
    </ResponsiveDialogContent>
</ResponsiveDialog>
