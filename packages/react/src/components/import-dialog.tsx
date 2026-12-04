import { router } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import type { Importer } from '@/types';

/** How much of the file the dialog reads for its header row. */
const HEADER_BYTES = 64 * 1024;

type Props = {
    importer: Importer;
    /** The endpoint that starts the import. */
    url: string;
    /** The resource's slug, whose cached pages an import invalidates. */
    slug: string;
    /** The resource's plural label, which the heading names. */
    label: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

/**
 * The dialog of a list's CSV import: the file, then for each of the import's columns, the file's column that it reads,
 * guessed from the header row by the column's label or name. The server reads the file again and checks it before any
 * row is written, then writes the rows over a queue batch and notifies the user once it's done.
 */
export function ImportDialog({ importer, url, slug, label, open, onOpenChange }: Props) {
    const t = useTranslator();
    const id = useId();
    const [file, setFile] = useState<File | null>(null);
    const [headers, setHeaders] = useState<string[]>([]);
    const [mapping, setMapping] = useState<Record<string, string>>({});
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const choose = async (chosen: File | null) => {
        setFile(chosen);
        setErrors({});
        const found = chosen ? headerRow(await chosen.slice(0, HEADER_BYTES).text()) : [];
        setHeaders(found);
        setMapping(Object.fromEntries(importer.columns.map((column) => [column.name, guess(column, found)])));
    };
    const submit = () =>
        router.post(
            url,
            { file, mapping },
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
                },
            },
        );
    const skip = t('imports.dialog.skip');
    const items = [{ value: '', label: skip }, ...headers.map((header) => ({ value: header, label: header }))];

    return (
        <Dialog open={open} onOpenChange={(next) => !processing && onOpenChange(next)}>
            <DialogContent className="sm:max-w-lg!">
                <DialogHeader>
                    <DialogTitle>{t('imports.dialog.heading', { label })}</DialogTitle>
                    <DialogDescription>{t('imports.dialog.description', { max: importer.maxRows })}</DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <Field data-invalid={!!errors.file || undefined}>
                        <FieldLabel htmlFor={`${id}-file`}>{t('imports.dialog.file')}</FieldLabel>
                        <Input
                            id={`${id}-file`}
                            type="file"
                            accept=".csv,.txt,text/csv"
                            aria-invalid={!!errors.file || undefined}
                            onChange={(event) => void choose(event.target.files?.[0] ?? null)}
                        />
                        <FieldError>{errors.file}</FieldError>
                    </Field>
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
                                        <FieldLabel htmlFor={`${id}-${column.name}`} className="flex-1 font-normal">
                                            {column.label}
                                            {column.isMappingRequired && (
                                                <span aria-hidden className="text-destructive">
                                                    *
                                                </span>
                                            )}
                                        </FieldLabel>
                                        <div className="flex flex-1 flex-col gap-1">
                                            <Select
                                                items={items}
                                                value={mapping[column.name] ?? ''}
                                                onValueChange={(value) =>
                                                    setMapping((current) => ({
                                                        ...current,
                                                        [column.name]: value ?? '',
                                                    }))
                                                }
                                            >
                                                <SelectTrigger
                                                    id={`${id}-${column.name}`}
                                                    aria-invalid={!!error || undefined}
                                                    className="w-full"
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
                    <Button variant="outline" disabled={processing} onClick={() => onOpenChange(false)}>
                        {t('actions.cancel')}
                    </Button>
                    <Button disabled={!file || processing} aria-busy={processing || undefined} onClick={submit}>
                        {processing && <LoaderCircleIcon className="animate-spin" />}
                        {t('imports.dialog.submit')}
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    );
}

/** The header that the column reads unless the user chooses another: the one that is its label or name. */
function guess(column: Importer['columns'][number], headers: string[]): string {
    const names = [column.label, column.name].map((name) => name.trim().toLowerCase());
    return headers.find((header) => names.includes(header.trim().toLowerCase())) ?? '';
}

/** The cells of the first row of a CSV file's text, as RFC 4180 quotes them, after any byte order mark. */
export function headerRow(text: string): string[] {
    const cells: string[] = [];
    let cell = '';
    let quoted = false;
    const source = text.replace(/^﻿/, '');
    for (let index = 0; index < source.length; index++) {
        const char = source[index];
        if (quoted && char === '"' && source[index + 1] === '"') {
            cell += '"';
            index++;
        } else if (char === '"' && (quoted || cell === '')) {
            quoted = !quoted;
        } else if (char === ',' && !quoted) {
            cells.push(cell);
            cell = '';
        } else if ((char === '\n' || char === '\r') && !quoted) {
            break;
        } else {
            cell += char;
        }
    }
    cells.push(cell);
    return cells.some((header) => header.trim() !== '') ? cells : [];
}
