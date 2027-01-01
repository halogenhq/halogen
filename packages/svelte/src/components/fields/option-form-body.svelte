<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Loaded with the first save that another overtook.
    const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.svelte'), 'ConflictDialog');

    // Keeps the option form's errors off the fields of the page's own form.
    const ERROR_BAG = 'optionForm';

    const isEmpty = (value: unknown) => value == null || value === '' || (Array.isArray(value) && !value.length);
</script>

<script lang="ts">
    import { shownFields, type OptionForm, type SelectOption } from '@halogenhq/core';
    import { onMount, untrack } from 'svelte';
    import FileProps from '@/components/files/file-props.svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { Button } from '@/components/patterns/button';
    import { DIALOG_BODY } from '@/components/patterns/responsive-dialog';
    import SubmitButton from '@/components/submit-button.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { DialogFooter } from '@/components/ui/dialog';
    import { FieldGroup } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';

    // The form and its buttons, on a store that starts from the record to edit, or from `draft` for a create.
    let {
        form,
        url,
        draft,
        heading,
        busy = $bindable(),
        onSaved,
        onCancel,
    }: {
        form: OptionForm;
        url: string;
        draft?: Record<string, string>;
        // The dialog's heading, where the focus waits for the form.
        heading: () => HTMLElement | null;
        busy: boolean;
        onSaved: (option: SelectOption) => void;
        onCancel: () => void;
    } = $props();
    const t = useTranslator();
    let element: HTMLElement;
    const record = untrack(() => form.record ?? undefined);
    const operation = record ? 'edit' : 'create';

    function filled() {
        if (record || !draft) return undefined;
        const names = new Set(shownFields(form.form.components, operation).map((field) => field.name));
        const kept = Object.entries(draft).filter(([name]) => names.has(name));
        return kept.length > 0 ? Object.fromEntries(kept) : undefined;
    }
    const starting = filled();
    const store = useFormStore(() => ({
        components: form.form.components,
        operation,
        record,
        entryStatesOn: operation,
        draft: starting,
    }));
    const processing = useFormSelector(store, (state) => state.processing);
    const conflicts = useFormSelector(store, (state) => state.conflicts);
    $effect(() => {
        busy = processing.current;
    });

    onMount(() => {
        // On a touch screen the keyboard would cover the form before it is read.
        if (document.activeElement !== heading() || window.matchMedia('(pointer: coarse)').matches) return;
        const { fields, values } = store.getSnapshot();
        const empty = record ? [] : fields.filter(({ name }) => isEmpty(values[name]));
        for (const { name } of [...empty, ...fields]) {
            const control = element.querySelector<HTMLElement>(`#${CSS.escape(name)}`);
            control?.focus();
            if (control && document.activeElement === control) return;
        }
    });

    function submit(event: SubmitEvent) {
        event.preventDefault();
        store.submit(record ? 'patch' : 'post', url, {
            // The page reloads nothing but the errors, and keeps its own form as the user left it.
            only: ['errors'],
            errorBag: ERROR_BAG,
            preserveState: true,
            preserveScroll: true,
            onFlash: (flash) => flash.option && onSaved(flash.option),
        });
    }
</script>

<form bind:this={element} class="contents" novalidate onsubmit={submit}>
    <FieldGroup class={DIALOG_BODY}>
        <FileProps value={null}>
            <FormRenderer
                {store}
                resourceUrl={form.resourceUrl}
                optionLabels={form.optionLabels}
                columns={form.form.columns}
                recordKey={form.recordKey ?? undefined}
                files={{
                    target: { resource: form.resource, record: form.recordKey ?? undefined },
                    urls: form.fileUrls,
                    downloadUrls: form.downloadUrls,
                    details: form.fileDetails,
                }}
            />
        </FileProps>
    </FieldGroup>
    <DialogFooter>
        <Button type="button" variant="outline" disabled={processing.current} onclick={onCancel}>
            {t('actions.cancel')}
        </Button>
        <SubmitButton pending={processing.current}>
            {t(record ? 'resources.form.save' : 'resources.form.create')}
        </SubmitButton>
    </DialogFooter>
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
