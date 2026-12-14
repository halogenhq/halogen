import { colorClass, resourceCacheTag, type Importer } from '@halogenhq/core';
import { guessHeader, IMPORT_HEADER_BYTES, importHeaders, importMapping, isWorkbook } from '@halogenhq/core/import';
import { router } from '@inertiajs/react';
import { DownloadIcon, LoaderCircleIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { Button } from '@/components/ui/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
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
import { controlSurface, fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

/** The files that the import reads: CSV files and Excel workbooks. */
const ACCEPT = '.csv,.txt,text/csv,.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';

type Props = {
    importer: Importer;
    /** The endpoint that starts the import, under which its example file is. */
    url: string;
    /** The resource's slug, whose cached pages an import invalidates. */
    slug: string;
    /** The resource's plural label, which the heading names. */
    label: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

/**
 * The dialog of a list's import: the file, a CSV file or an Excel workbook, dropped, pasted or picked on UI SDK's File
 * Input, then for each of the import's columns, the file's column that it reads. Before a file is chosen, it lists the
 * columns that the import reads, with those it requires and their examples. The dialog reads a CSV file's header row
 * and guesses each column's header by its label, name or guesses; a workbook's headers are the server's to read, which
 * matches them by the same rules. The server reads the file again and checks it before any row is written, then writes
 * the rows over a queue batch, shows its progress among the user's runs and notifies the user once it's done.
 */
export function ImportDialog({ importer, url, slug, label, open, onOpenChange }: Props) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const id = useId();
    const [file, setFile] = useState<File | null>(null);
    const [headers, setHeaders] = useState<string[]>([]);
    const [picked, setPicked] = useState<Record<string, string>>({});
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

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
            { file, mapping: importMapping(importer, headers, picked) },
            {
                forceFormData: true,
                preserveScroll: true,
                invalidateCacheTags: resourceCacheTag(slug),
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: (failed) => setErrors(failed),
                onSuccess: () => {
                    onOpenChange(false);
                    setFile(null);
                    setHeaders([]);
                    setPicked({});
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
                    <DialogTitle>{t('imports.dialog.heading', { label })}</DialogTitle>
                    <DialogDescription>
                        {t('imports.dialog.description', {
                            max: new Intl.NumberFormat(locale).format(importer.maxRows),
                        })}
                    </DialogDescription>
                </DialogHeader>
                <FieldGroup>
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
                                            column.isMappingRequired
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
                                            {column.isMappingRequired && (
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
                                                <SelectContent>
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
                        disabled={!file || processing}
                        aria-busy={processing || undefined}
                        onClick={submit}
                    >
                        {processing && <LoaderCircleIcon className="animate-spin" />}
                        {t('imports.dialog.submit')}
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
