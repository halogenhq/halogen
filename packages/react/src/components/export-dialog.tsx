import {
    colorClass,
    errorsUnder,
    type Action,
    type Exporter,
    type ExportFormat,
    type FormStore,
    type Records,
    type Resource,
} from '@halogenhq/core';
import { recordsTotal } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/react';
import { useId, useState } from 'react';
import { chunks } from '@/components/actions/action-chunks';
import { recordHeading } from '@/components/actions/builtin-actions';
import { controlSurface } from '@/components/fields/control-state';
import { PendingLabel } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Field, FieldContent, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { toast } from '@/lib/toast';

const TransferOptions = lazyExport(chunks.transferOptions, 'TransferOptions');

// An export holds every matching record, whatever the page.
const PAGING = ['page', 'per_page', 'cursor', 'total'];

// The server names any other kind of file.
const FORMATS: Record<string, string> = {
    csv: 'CSV',
    xlsx: 'Excel (XLSX)',
};

type Props = {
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
    onOpenChange: (open: boolean) => void;
};

// A file that streams downloads at once, through the one-time link that the server answers with. A queued one sends a
// notification once it is written, which the server's toast says.
export function ExportDialog({
    action,
    exporter,
    url,
    resourceUrl,
    label,
    keys,
    except,
    count,
    open,
    onOpenChange,
}: Props) {
    const t = useTranslator();
    const id = useId();
    const { url: pageUrl, props } = usePage<{
        records?: Records;
        resource?: Resource;
    }>();
    const [columns, setColumns] = useState(() =>
        exporter.columns.filter((column) => column.selected).map((column) => column.name),
    );
    const [format, setFormat] = useState<ExportFormat>(exporter.formats[0] ?? 'csv');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    // None until the options' fields show.
    const [options, setOptions] = useState<FormStore | null>(null);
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
                ...(options ? { options: options.getSnapshot().submitted } : {}),
            },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setProcessing(true),
                onError: (failed) => {
                    answered = true;
                    setErrors(failed);
                    options?.setErrors(errorsUnder(failed, 'options'));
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
                    <DialogTitle>{recordHeading(action, t) ?? t('exports.dialog.heading', { label })}</DialogTitle>
                    <DialogDescription>
                        {action.modalDescription ??
                            (rows === null
                                ? t('exports.dialog.description')
                                : t('exports.dialog.rows', { count: rows }))}
                    </DialogDescription>
                </DialogHeader>
                <FieldGroup className={DIALOG_BODY}>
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
                    {exporter.options && (
                        <Suspense>
                            <TransferOptions
                                components={exporter.options}
                                url={url}
                                resourceUrl={resourceUrl}
                                storeRef={setOptions}
                            />
                        </Suspense>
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
                        disabled={columns.length === 0 || processing || (!!exporter.options && !options)}
                        focusableWhenDisabled={processing}
                        aria-busy={processing || undefined}
                        onClick={submit}
                    >
                        <PendingLabel pending={processing}>
                            {action.modalSubmitActionLabel ?? t('exports.dialog.submit')}
                        </PendingLabel>
                    </Button>
                </DialogFooter>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
