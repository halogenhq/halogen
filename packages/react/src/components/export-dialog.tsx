import { colorClass, type Exporter, type ExportFormat, type Records, type Resource } from '@halogenhq/core';
import { recordsTotal } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Field, FieldContent, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/** The query string parameters of the list that an export leaves out, as it holds every matching record. */
const PAGING = ['page', 'per_page', 'cursor', 'total'];

/** The names of the built-in kinds of file, as the dialog offers them; the server names any other. */
const FORMATS: Record<string, string> = {
    csv: 'CSV',
    xlsx: 'Excel (XLSX)',
};

type Props = {
    exporter: Exporter;
    /** The endpoint that starts the export. */
    url: string;
    /** The resource's plural label, which the heading names. */
    label: string;
    /** The route keys of the selected records, which the file holds alone, or none for every matching record. */
    keys?: string[];
    /** The route keys of the matching records that the file leaves out, those deselected after selecting every one. */
    except?: string[];
    /** How many records the selection holds, or none for the list's own total. */
    count?: number;
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

/**
 * The dialog of a list's export: the columns that the file holds, checked as the table shows them, the kind of file,
 * when the export offers more than one, and how many records the file holds. The export downloads the records that the
 * list's search, filters, tab and sort select, or the selected ones. A file that streams downloads at once, through
 * the one-time link that the server answers with; a queued one sends a notification once it is written, which the
 * server's toast says.
 */
export function ExportDialog({ exporter, url, label, keys, except, count, open, onOpenChange }: Props) {
    const t = useTranslator();
    const id = useId();
    const { url: pageUrl, props } = usePage<{
        records?: Records;
        resource?: Resource;
    }>();
    const [columns, setColumns] = useState(() =>
        exporter.columns.filter((column) => column.isSelected).map((column) => column.name),
    );
    const [format, setFormat] = useState<ExportFormat>(exporter.formats[0] ?? 'csv');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const rows = count ?? (props.records ? recordsTotal(props.records, props.resource?.table.countLimit) : null);

    const check = (name: string, on: boolean) =>
        // The file keeps the export's order of its columns, whatever order the user checks them in.
        setColumns((current) =>
            exporter.columns
                .map((column) => column.name)
                .filter((column) => (column === name ? on : current.includes(column))),
        );
    const submit = () => {
        const query = new URL(pageUrl, window.location.origin).searchParams;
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
            },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setProcessing(true),
                onError: (failed) => {
                    answered = true;
                    setErrors(failed);
                },
                onSuccess: () => {
                    answered = true;
                    onOpenChange(false);
                },
                onFinish: () => {
                    setProcessing(false);
                    // A streamed file leaves the page for its download link, which answers neither.
                    if (answered) return;
                    onOpenChange(false);
                    toast({ status: 'info', title: t('exports.dialog.downloading') });
                },
            },
        );
    };

    return (
        <ResponsiveDialog open={open} onOpenChange={(next) => !processing && onOpenChange(next)}>
            <ResponsiveDialogContent className="sm:max-w-lg!">
                <DialogHeader>
                    <DialogTitle>{t('exports.dialog.heading', { label })}</DialogTitle>
                    <DialogDescription>
                        {rows === null ? t('exports.dialog.description') : t('exports.dialog.rows', { count: rows })}
                    </DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <FieldSet data-invalid={!!errors.columns || undefined}>
                        <FieldLegend variant="label">{t('exports.dialog.columns')}</FieldLegend>
                        <div className="grid gap-3 sm:grid-cols-2">
                            {exporter.columns.map((column, index) => (
                                <Field key={column.name} orientation="horizontal">
                                    <Checkbox
                                        id={`${id}-column-${index}`}
                                        checked={columns.includes(column.name)}
                                        onCheckedChange={(on) => check(column.name, on === true)}
                                        aria-invalid={!!errors.columns || undefined}
                                    />
                                    <FieldContent>
                                        <FieldLabel htmlFor={`${id}-column-${index}`} className="font-normal">
                                            {column.label}
                                        </FieldLabel>
                                    </FieldContent>
                                </Field>
                            ))}
                        </div>
                        <FieldError>{errors.columns}</FieldError>
                    </FieldSet>
                    {exporter.formats.length > 1 && (
                        <FieldSet data-invalid={!!errors.format || undefined}>
                            <FieldLegend id={`${id}-format`} variant="label">
                                {t('exports.dialog.format')}
                            </FieldLegend>
                            <RadioGroup
                                value={format}
                                onValueChange={(next) => setFormat(next as ExportFormat)}
                                aria-labelledby={`${id}-format`}
                                className="flex flex-wrap gap-x-6 gap-y-3"
                            >
                                {exporter.formats.map((option) => (
                                    <Field key={option} orientation="horizontal" className="w-auto">
                                        <RadioGroupItem id={`${id}-format-${option}`} value={option} />
                                        <FieldLabel htmlFor={`${id}-format-${option}`} className="font-normal">
                                            {exporter.formatLabels?.[option] ?? FORMATS[option] ?? option}
                                        </FieldLabel>
                                    </Field>
                                ))}
                            </RadioGroup>
                            <FieldError>{errors.format}</FieldError>
                        </FieldSet>
                    )}
                </FieldGroup>
                <DialogFooter>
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
                        disabled={columns.length === 0 || processing}
                        aria-busy={processing || undefined}
                        onClick={submit}
                    >
                        {processing && <LoaderCircleIcon className="animate-spin" />}
                        {t('exports.dialog.submit')}
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
