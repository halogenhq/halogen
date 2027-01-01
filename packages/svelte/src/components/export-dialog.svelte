<script module lang="ts">
    import { chunks } from '@/components/actions/action-chunks';
    import { lazyPart } from '@/lib/lazy';

    const TransferOptions = lazyPart(chunks.transferOptions, 'TransferOptions');

    // An export holds every matching record, whatever the page.
    const PAGING = ['page', 'per_page', 'cursor', 'total'];

    // The server names any other kind of file.
    const FORMATS: Record<string, string> = {
        csv: 'CSV',
        xlsx: 'Excel (XLSX)',
    };
</script>

<script lang="ts">
    import {
        errorsUnder,
        type Action,
        type Exporter,
        type ExportFormat,
        type FormStore,
        type Records,
        type Resource,
    } from '@halogenhq/core';
    import { recordHeading } from '@halogenhq/core/action-items';
    import { recordsTotal } from '@halogenhq/core/table';
    import { router, usePage } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import Suspense from '@/components/suspense.svelte';
    import { Checkbox } from '@/components/ui/checkbox';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import {
        Field,
        FieldContent,
        FieldError,
        FieldGroup,
        FieldLabel,
        FieldLegend,
        FieldSet,
    } from '@/components/ui/field';
    import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';

    // A file that streams downloads at once, through the one-time link that the server answers with. A queued one sends
    // a notification once it is written, which the server's toast says.
    let {
        action,
        exporter,
        url,
        resourceUrl,
        label,
        keys,
        except,
        count,
        open = $bindable(),
    }: {
        // Its modal's words show in place of the dialog's own.
        action: Action;
        exporter: Exporter;
        url: string;
        // Under which the options' fields find what they show.
        resourceUrl: string;
        // Plural, for the heading.
        label: string;
        // The selected records, or none for every matching record.
        keys?: string[];
        // Those deselected after selecting every matching record.
        except?: string[];
        // The selection's, or none for the list's own total.
        count?: number;
        open: boolean;
    } = $props();
    const t = useTranslator();
    const id = $props.id();
    const page = usePage<{ records?: Records; resource?: Resource }>();
    let columns = $state.raw(
        untrack(() => exporter.columns.filter((column) => column.selected).map((column) => column.name)),
    );
    let format = $state<ExportFormat>(untrack(() => exporter.formats[0] ?? 'csv'));
    let errors = $state.raw<Record<string, string>>({});
    let processing = $state(false);
    // None until the options' fields show.
    let options = $state.raw<FormStore | null>(null);
    const rows = $derived(
        count ?? (page.props.records ? recordsTotal(page.props.records, page.props.resource?.table.countLimit) : null),
    );
    const description = $derived(
        action.modalDescription ?? (rows === null ? null : t('exports.dialog.rows', { count: rows })),
    );

    // The file keeps the export's order of its columns, whatever order the user checks them in.
    function check(name: string, on: boolean) {
        columns = exporter.columns
            .map((column) => column.name)
            .filter((column) => (column === name ? on : columns.includes(column)));
    }

    function submit() {
        const query = new URL(page.url, window.location.origin).searchParams;
        for (const name of PAGING) query.delete(name);
        let answered = false;
        router.post(
            url,
            {
                query: query.toString(),
                columns,
                format,
                ...(keys ? { keys } : {}),
                ...(except?.length ? { except } : {}),
                ...(options ? { options: options.getSnapshot().submitted } : {}),
            },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => (processing = true),
                onError: (failed) => {
                    answered = true;
                    errors = failed;
                    options?.setErrors(errorsUnder(failed, 'options'));
                },
                onSuccess: () => {
                    answered = true;
                    open = false;
                },
                onFinish: () => {
                    processing = false;
                    // A streamed file leaves the page for its download link, which answers neither.
                    if (answered) return;
                    open = false;
                    void toast({ status: 'info', title: t('exports.dialog.downloading') });
                },
            },
        );
    }

    function change(next: boolean) {
        if (!processing) open = next;
    }
</script>

<ResponsiveDialog bind:open={() => open, change}>
    <ResponsiveDialogContent class="sm:max-w-lg!">
        <DialogHeader>
            <DialogTitle>{recordHeading(action, t) ?? t('exports.dialog.heading', { label })}</DialogTitle>
            {#if description}<DialogDescription>{description}</DialogDescription>{/if}
        </DialogHeader>
        <FieldGroup class={DIALOG_BODY}>
            <FieldSet data-invalid={!!errors.columns || undefined}>
                <FieldLegend variant="label">{t('exports.dialog.columns')}</FieldLegend>
                <div class="grid gap-3 sm:grid-cols-2">
                    {#each exporter.columns as column, index (column.name)}
                        <Field orientation="horizontal" class="choice-row">
                            <Checkbox
                                id={`${id}-column-${index}`}
                                bind:checked={
                                    () => columns.includes(column.name), (on) => check(column.name, on === true)
                                }
                                aria-invalid={!!errors.columns || undefined}
                            />
                            <FieldContent>
                                <FieldLabel for={`${id}-column-${index}`} class="font-normal">
                                    {column.label}
                                </FieldLabel>
                            </FieldContent>
                        </Field>
                    {/each}
                </div>
                {#if errors.columns}<FieldError>{errors.columns}</FieldError>{/if}
            </FieldSet>
            {#if exporter.formats.length > 1}
                <FieldSet data-invalid={!!errors.format || undefined}>
                    <FieldLegend id={`${id}-format`} variant="label">{t('exports.dialog.format')}</FieldLegend>
                    <RadioGroup
                        bind:value={() => format, (next) => (format = next as ExportFormat)}
                        aria-labelledby={`${id}-format`}
                        class="flex flex-wrap gap-x-6 gap-y-3"
                    >
                        {#each exporter.formats as option (option)}
                            <Field orientation="horizontal" class="choice-row w-auto">
                                <RadioGroupItem id={`${id}-format-${option}`} value={option} />
                                <FieldLabel for={`${id}-format-${option}`} class="font-normal">
                                    {exporter.formatLabels?.[option] ?? FORMATS[option] ?? option}
                                </FieldLabel>
                            </Field>
                        {/each}
                    </RadioGroup>
                    {#if errors.format}<FieldError>{errors.format}</FieldError>{/if}
                </FieldSet>
            {/if}
            {#if exporter.options}
                <Suspense>
                    <TransferOptions
                        components={exporter.options}
                        optionLabels={exporter.optionLabels}
                        {url}
                        {resourceUrl}
                        onStore={(store) => (options = store)}
                    />
                </Suspense>
            {/if}
        </FieldGroup>
        <DialogFooter>
            <Button variant="outline" disabled={processing} onclick={() => (open = false)}>
                {t('actions.cancel')}
            </Button>
            <Button
                pending={processing}
                disabled={columns.length === 0 || (!!exporter.options && !options)}
                onclick={submit}
            >
                {action.modalSubmitActionLabel ?? t('exports.dialog.submit')}
            </Button>
        </DialogFooter>
    </ResponsiveDialogContent>
</ResponsiveDialog>
