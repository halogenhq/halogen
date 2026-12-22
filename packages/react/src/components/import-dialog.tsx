import { colorClass, errorsUnder, resourceCacheTag, type Action, type FormStore, type Importer } from '@halogenhq/core';
import { guessHeader, IMPORT_HEADER_BYTES, importHeaders, importMapping, isWorkbook } from '@halogenhq/core/import';
import { router } from '@inertiajs/react';
import { DownloadIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { chunks } from '@/components/actions/action-chunks';
import { PendingLabel } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { FileDropZone } from '@/components/fields/file-drop-zone';
import { DescriptionList } from '@/components/patterns/description-list';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { recordHeading } from '@/components/actions/builtin-actions';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

const TransferOptions = lazyExport(chunks.transferOptions, 'TransferOptions');

// CSV files and Excel workbooks.
const ACCEPT = '.csv,.txt,text/csv,.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';

type Props = {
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
    onOpenChange: (open: boolean) => void;
};

// The dialog reads a CSV file's header row, and the server a workbook's, by the same rules. The server reads the file
// again and checks it before any row is written, then writes the rows over a queue batch.
export function ImportDialog({ action, importer, url, resourceUrl, slug, label, open, onOpenChange }: Props) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const id = useId();
    const [file, setFile] = useState<File | null>(null);
    const [headers, setHeaders] = useState<string[]>([]);
    const [picked, setPicked] = useState<Record<string, string>>({});
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    // None until the options' fields show. The next import's start from their defaults again.
    const [options, setOptions] = useState<FormStore | null>(null);
    const [started, setStarted] = useState(0);

    const choose = async (chosen: File | null) => {
        setFile(chosen);
        setErrors({});
        setPicked({});
        const isCsv = chosen && !isWorkbook(chosen.name);
        const start = isCsv ? new Uint8Array(await chosen.slice(0, IMPORT_HEADER_BYTES).arrayBuffer()) : undefined;
        setHeaders(start ? importHeaders(start, importer) : []);
    };
    const submit = () =>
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
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: (failed) => {
                    setErrors(failed);
                    options?.setErrors(errorsUnder(failed, 'options'));
                },
                onSuccess: () => {
                    onOpenChange(false);
                    setFile(null);
                    setHeaders([]);
                    setPicked({});
                    setStarted((imports) => imports + 1);
                },
            },
        );
    const skip = t('imports.dialog.skip');
    const items = [{ value: '', label: skip }, ...headers.map((header) => ({ value: header, label: header }))];
    const workbook = file !== null && isWorkbook(file.name);
    // Without a header row to pick from, a column's missing header is an error of the file.
    const fileErrors = [
        errors.file,
        ...(headers.length > 0
            ? []
            : importer.columns.map((column) => errors[`mapping.${column.name}`]).filter(Boolean)),
    ].filter(Boolean);

    return (
        <ResponsiveDialog open={open} onOpenChange={(next) => !processing && onOpenChange(next)}>
            <ResponsiveDialogContent className="sm:max-w-lg!">
                <DialogHeader>
                    <DialogTitle>{recordHeading(action, t) ?? t('imports.dialog.heading', { label })}</DialogTitle>
                    <DialogDescription>
                        {action.modalDescription ??
                            t('imports.dialog.description', {
                                max: new Intl.NumberFormat(locale).format(importer.maxRows),
                            })}
                    </DialogDescription>
                </DialogHeader>
                <FieldGroup className={DIALOG_BODY}>
                    <Field data-invalid={fileErrors.length > 0 || undefined}>
                        <FieldLabel htmlFor={`${id}-file`}>{t('imports.dialog.file')}</FieldLabel>
                        <FileDropZone
                            id={`${id}-file`}
                            multiple={false}
                            accept={ACCEPT}
                            room={1}
                            replacing={file !== null}
                            invalid={fileErrors.length > 0}
                            ariaDescribedBy={`${id}-file-hint`}
                            onFiles={(files) => void choose(files[0] ?? null)}
                        >
                            {file && <span className="min-w-0 truncate font-medium text-foreground">{file.name}</span>}
                        </FileDropZone>
                        <FieldDescription id={`${id}-file-hint`}>
                            {workbook ? t('imports.dialog.workbook') : t('imports.dropzone.hint')}
                        </FieldDescription>
                        <FieldError errors={fileErrors.map((message) => ({ message }))} />
                    </Field>
                    {headers.length === 0 && (
                        <FieldSet>
                            <FieldLegend variant="label">{t('imports.columns.expected')}</FieldLegend>
                            <DescriptionList
                                items={importer.columns.map((column) => ({
                                    key: column.name,
                                    label: column.label,
                                    value: [
                                        t(
                                            column.requiredMapping
                                                ? 'imports.columns.required'
                                                : 'imports.columns.optional',
                                        ),
                                        column.example
                                            ? t('imports.columns.example', { example: column.example })
                                            : null,
                                    ]
                                        .filter(Boolean)
                                        .join(' · '),
                                }))}
                            />
                        </FieldSet>
                    )}
                    {headers.length > 0 && (
                        <FieldSet>
                            <FieldLegend variant="label">{t('imports.dialog.columns')}</FieldLegend>
                            {importer.columns.map((column) => {
                                const error = errors[`mapping.${column.name}`];
                                return (
                                    <Field
                                        key={column.name}
                                        orientation="horizontal"
                                        data-invalid={!!error || undefined}
                                    >
                                        {/*
                                         * Half the row each, so that the selects line up whatever their labels. The
                                         * horizontal field grows its label from its content, which `flex-1!` outranks.
                                         */}
                                        <FieldLabel
                                            htmlFor={`${id}-${column.name}`}
                                            className="min-w-0 flex-1! font-normal wrap-break-word"
                                        >
                                            {column.label}
                                            {column.requiredMapping && (
                                                <span aria-hidden className="text-destructive">
                                                    *
                                                </span>
                                            )}
                                        </FieldLabel>
                                        <div className="flex min-w-0 flex-1 flex-col gap-1">
                                            <Select
                                                items={items}
                                                value={picked[column.name] ?? guessHeader(column, headers) ?? ''}
                                                onValueChange={(value) =>
                                                    setPicked((current) => ({
                                                        ...current,
                                                        [column.name]: value ?? '',
                                                    }))
                                                }
                                            >
                                                <SelectTrigger
                                                    id={`${id}-${column.name}`}
                                                    aria-invalid={!!error || undefined}
                                                    className={cn('w-full', fieldSurface)}
                                                >
                                                    <SelectValue />
                                                </SelectTrigger>
                                                <SelectContent className="p-1">
                                                    {items.map((item) => (
                                                        <SelectItem key={item.value} value={item.value}>
                                                            {item.label}
                                                        </SelectItem>
                                                    ))}
                                                </SelectContent>
                                            </Select>
                                            <FieldError>{error}</FieldError>
                                        </div>
                                    </Field>
                                );
                            })}
                        </FieldSet>
                    )}
                    {importer.options && (
                        <Suspense>
                            <TransferOptions
                                key={started}
                                components={importer.options}
                                url={url}
                                resourceUrl={resourceUrl}
                                storeRef={setOptions}
                            />
                        </Suspense>
                    )}
                </FieldGroup>
                <DialogFooter>
                    <Button variant="ghost" className="sm:me-auto" render={<a href={`${url}/example`} download />}>
                        <DownloadIcon aria-hidden="true" />
                        {t('imports.dialog.example')}
                    </Button>
                    <Button
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        disabled={processing}
                        onClick={() => onOpenChange(false)}
                    >
                        {t('actions.cancel')}
                    </Button>
                    <Button
                        className={cn('h-control', colorClass('primary', 'solid'))}
                        disabled={!file || processing || (!!importer.options && !options)}
                        focusableWhenDisabled={processing}
                        aria-busy={processing || undefined}
                        onClick={submit}
                    >
                        <PendingLabel pending={processing}>
                            {action.modalSubmitActionLabel ?? t('imports.dialog.submit')}
                        </PendingLabel>
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
