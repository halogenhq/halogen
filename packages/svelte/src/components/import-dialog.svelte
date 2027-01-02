<script module lang="ts">
    import { chunks } from '@/components/actions/action-chunks';
    import { lazyPart } from '@/lib/lazy';

    const TransferOptions = lazyPart(chunks.transferOptions, 'TransferOptions');

    // CSV files and Excel workbooks.
    const ACCEPT = '.csv,.txt,text/csv,.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';
</script>

<script lang="ts">
    import { errorsUnder, resourceCacheTag, type Action, type FormStore, type Importer } from '@halogenhq/core';
    import { recordHeading } from '@halogenhq/core/action-items';
    import { guessHeader, IMPORT_HEADER_BYTES, importHeaders, importMapping, isWorkbook } from '@halogenhq/core/import';
    import { router } from '@inertiajs/svelte';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import FileDropZone from '@/components/fields/file-drop-zone.svelte';
    import { Button } from '@/components/patterns/button';
    import DescriptionList from '@/components/patterns/description-list.svelte';
    import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import Suspense from '@/components/suspense.svelte';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import {
        Field,
        FieldDescription,
        FieldError,
        FieldGroup,
        FieldLabel,
        FieldLegend,
        FieldSet,
    } from '@/components/ui/field';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // The dialog reads a CSV file's header row, and the server a workbook's, by the same rules. The server reads the
    // file again and checks it before any row is written, then writes the rows over a queue batch.
    let {
        action,
        importer,
        url,
        resourceUrl,
        slug,
        label,
        open = $bindable(),
    }: {
        // Its modal's words show in place of the dialog's own.
        action: Action;
        importer: Importer;
        // The import's example file is under it too.
        url: string;
        // Under which the options' fields find what they show.
        resourceUrl: string;
        // An import invalidates the resource's cached pages.
        slug: string;
        // Plural, for the heading.
        label: string;
        open: boolean;
    } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const id = $props.id();
    let file = $state.raw<File | null>(null);
    let headers = $state.raw<string[]>([]);
    let picked = $state.raw<Record<string, string>>({});
    let errors = $state.raw<Record<string, string>>({});
    let processing = $state(false);
    // None until the options' fields show. The next import's start from their defaults again.
    let options = $state.raw<FormStore | null>(null);
    let started = $state(0);

    async function choose(chosen: File | null) {
        file = chosen;
        errors = {};
        picked = {};
        const isCsv = chosen && !isWorkbook(chosen.name);
        const start = isCsv ? new Uint8Array(await chosen.slice(0, IMPORT_HEADER_BYTES).arrayBuffer()) : undefined;
        headers = start ? importHeaders(start, importer) : [];
    }

    function submit() {
        router.post(
            url,
            {
                file,
                mapping: importMapping(importer, headers, picked),
                // As JSON, since a form's body sends each value as text.
                ...(options ? { options: JSON.stringify(options.getSnapshot().submitted) } : {}),
            },
            {
                forceFormData: true,
                preserveScroll: true,
                invalidateCacheTags: resourceCacheTag(slug),
                onStart: () => (processing = true),
                onFinish: () => (processing = false),
                onError: (failed) => {
                    errors = failed;
                    options?.setErrors(errorsUnder(failed, 'options'));
                },
                onSuccess: () => {
                    open = false;
                    file = null;
                    headers = [];
                    picked = {};
                    started += 1;
                },
            },
        );
    }

    function change(next: boolean) {
        if (!processing) open = next;
    }

    const items = $derived([
        { value: '', label: t('imports.dialog.skip') },
        ...headers.map((header) => ({ value: header, label: header })),
    ]);
    const workbook = $derived(file !== null && isWorkbook(file.name));
    // Without a header row to pick from, a column's missing header is an error of the file.
    const fileErrors = $derived(
        [
            errors.file,
            ...(headers.length > 0 ? [] : importer.columns.map((column) => errors[`mapping.${column.name}`])),
        ].filter(Boolean),
    );
    const expected = $derived(
        importer.columns.map((column) => ({
            key: column.name,
            label: column.label,
            value: [
                t(column.requiredMapping ? 'imports.columns.required' : 'imports.columns.optional'),
                column.example ? t('imports.columns.example', { example: column.example }) : null,
            ]
                .filter(Boolean)
                .join(' · '),
        })),
    );
</script>

{#snippet chosenFile()}<span class="min-w-0 truncate font-medium text-foreground">{file?.name}</span>{/snippet}

<ResponsiveDialog bind:open={() => open, change}>
    <ResponsiveDialogContent class="sm:max-w-lg!">
        <DialogHeader>
            <DialogTitle>{recordHeading(action, t) ?? t('imports.dialog.heading', { label })}</DialogTitle>
            {#if action.modalDescription}<DialogDescription>{action.modalDescription}</DialogDescription>{/if}
        </DialogHeader>
        <FieldGroup class={DIALOG_BODY}>
            <Field data-invalid={fileErrors.length > 0 || undefined}>
                <FieldLabel for={`${id}-file`}>{t('imports.dialog.file')}</FieldLabel>
                <FileDropZone
                    id={`${id}-file`}
                    label={t('imports.dialog.file')}
                    multiple={false}
                    accept={ACCEPT}
                    room={1}
                    replacing={file !== null}
                    invalid={fileErrors.length > 0}
                    ariaDescribedBy={`${id}-file-hint`}
                    onFiles={(files: File[]) => void choose(files[0] ?? null)}
                    children={file ? chosenFile : undefined}
                />
                <FieldDescription id={`${id}-file-hint`}>
                    {workbook
                        ? t('imports.dialog.workbook')
                        : t('imports.dropzone.hint', {
                              max: new Intl.NumberFormat(locale.current).format(importer.maxRows),
                          })}
                </FieldDescription>
                <FieldError errors={fileErrors.map((message) => ({ message }))} />
            </Field>
            {#if headers.length === 0}
                <FieldSet>
                    <FieldLegend variant="label">{t('imports.columns.expected')}</FieldLegend>
                    <DescriptionList items={expected} />
                </FieldSet>
            {:else}
                <FieldSet>
                    <FieldLegend variant="label">{t('imports.dialog.columns')}</FieldLegend>
                    {#each importer.columns as column (column.name)}
                        {const error = $derived(errors[`mapping.${column.name}`])}
                        <Field orientation="horizontal" data-invalid={!!error || undefined}>
                            <!-- Half the row each, so that the selects line up whatever their labels. The horizontal field
                            grows its label from its content, which `flex-1!` outranks. -->
                            <FieldLabel
                                for={`${id}-${column.name}`}
                                class="min-w-0 flex-1! font-normal wrap-break-word"
                            >
                                {column.label}
                                {#if column.requiredMapping}
                                    <span aria-hidden="true" class="text-destructive">*</span>
                                {/if}
                            </FieldLabel>
                            <div class="flex min-w-0 flex-1 flex-col gap-1">
                                <Select
                                    {items}
                                    bind:value={
                                        () => picked[column.name] ?? guessHeader(column, headers) ?? '',
                                        (value) => (picked = { ...picked, [column.name]: value ?? '' })
                                    }
                                >
                                    <SelectTrigger
                                        id={`${id}-${column.name}`}
                                        aria-invalid={!!error || undefined}
                                        class="w-full"
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            {#each items as item (item.value)}
                                                <SelectItem value={item.value}>{item.label}</SelectItem>
                                            {/each}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                                {#if error}<FieldError>{error}</FieldError>{/if}
                            </div>
                        </Field>
                    {/each}
                </FieldSet>
            {/if}
            {#if importer.options}
                {#key started}
                    <Suspense>
                        <TransferOptions
                            components={importer.options}
                            optionLabels={importer.optionLabels}
                            {url}
                            {resourceUrl}
                            onStore={(store) => (options = store)}
                        />
                    </Suspense>
                {/key}
            {/if}
        </FieldGroup>
        <DialogFooter>
            <Button variant="ghost" class="sm:me-auto">
                {#snippet render({ props, state, children })}
                    <a {...props} href={`${url}/example`} download>{@render children?.(state)}</a>
                {/snippet}
                <DownloadIcon aria-hidden="true" />
                {t('imports.dialog.example')}
            </Button>
            <Button variant="outline" disabled={processing} onclick={() => (open = false)}>
                {t('actions.cancel')}
            </Button>
            <Button pending={processing} disabled={!file || (!!importer.options && !options)} onclick={submit}>
                {action.modalSubmitActionLabel ?? t('imports.dialog.submit')}
            </Button>
        </DialogFooter>
    </ResponsiveDialogContent>
</ResponsiveDialog>
