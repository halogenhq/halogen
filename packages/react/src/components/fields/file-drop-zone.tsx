import { FileInput, FileInputDropzone, FileInputTrigger, type FileRejection } from '@ui-sdk/react/file-input';
import { UploadIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia } from '@/components/ui/empty';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type DropZoneProps = {
    // The browse button's, which the field's label names, so a press on the label opens the picker.
    id: string;
    // The field's, which the button's name starts with before the word that it shows.
    label: string;
    multiple: boolean;
    // The types that the field takes (see `accepted`).
    accept?: string;
    // How many more files the field takes: File Input takes the first ones and refuses the rest.
    room: number;
    // A smaller zone says so with its own button.
    replacing?: boolean;
    // Draws the zone as one low row, beside an avatar.
    row?: boolean;
    invalid?: boolean;
    ariaDescribedBy?: string;
    // A file pasted while the focus is in the zone counts as dropped.
    pastes?: boolean;
    onBlur?: () => void;
    // The files that File Input accepted.
    onFiles: (files: File[]) => void;
    className?: string;
    // Shows below the call to drop, such as the largest size.
    children?: ReactNode;
};

// File Input holds no file of its own: the field keeps tokens, so each accepted file goes to `onFiles` at once.
const NO_FILES: File[] = [];

// File Input checks the files' types and count, and announces what it took. It uploads nothing itself, so any field
// that takes files can use the zone.
export function FileDropZone({
    id,
    label,
    multiple,
    accept,
    room,
    replacing,
    row = false,
    invalid,
    ariaDescribedBy,
    pastes = true,
    onBlur,
    onFiles,
    className,
    children,
}: DropZoneProps) {
    const t = useTranslator();
    const [refused, setRefused] = useState<FileRejection[]>([]);
    const word = t(replacing ? 'forms.fields.file_upload.replace' : 'forms.fields.file_upload.browse');
    const trigger = (
        <FileInputTrigger
            id={id}
            aria-label={`${label}: ${word}`}
            aria-invalid={invalid}
            aria-describedby={ariaDescribedBy}
            onBlur={onBlur}
            render={
                replacing ? (
                    <Button type="button" variant="outline" size="sm" />
                ) : (
                    // In a sentence, the zone's edge says that it's invalid, and a thin ring keeps off the words.
                    <Button
                        type="button"
                        variant="link"
                        className="h-auto p-0 underline focus-visible:ring-2 aria-invalid:border-transparent aria-invalid:not-focus-visible:ring-0"
                    />
                )
            }
        >
            {word}
        </FileInputTrigger>
    );
    return (
        <FileInput
            value={NO_FILES}
            multiple={multiple}
            accept={accept}
            maxFiles={room}
            onValueChange={(_, details) => {
                if (details.reason === 'paste' && !pastes) return;
                setRefused([]);
                onFiles(details.added);
            }}
            onReject={setRefused}
            announcement={({ added }) =>
                added.length > 0 ? t('forms.fields.file_upload.added', { count: added.length }) : null
            }
            className={cn('flex flex-col gap-1', className)}
        >
            <FileInputDropzone
                render={<Empty />}
                className={cn(
                    'gap-2 border border-input data-dragging:bg-muted data-drag-reject:border-destructive',
                    replacing && 'flex-row flex-wrap justify-start p-2 text-start',
                    row && 'min-h-18 flex-row flex-wrap justify-center gap-x-3 gap-y-1 px-3 py-2',
                    invalid && 'border-destructive',
                )}
            >
                {replacing ? (
                    <>
                        {trigger}
                        <EmptyDescription>{t('forms.fields.file_upload.drop_replace')}</EmptyDescription>
                        {children && <EmptyDescription>{children}</EmptyDescription>}
                    </>
                ) : row ? (
                    <>
                        <EmptyDescription className="flex items-center gap-2">
                            <UploadIcon aria-hidden="true" className="size-4 shrink-0" />
                            <span>
                                {t('forms.fields.file_upload.drop')} {trigger}
                            </span>
                        </EmptyDescription>
                        {children && <EmptyDescription>{children}</EmptyDescription>}
                    </>
                ) : (
                    <EmptyHeader>
                        <EmptyMedia variant="icon">
                            <UploadIcon aria-hidden="true" />
                        </EmptyMedia>
                        <EmptyDescription>
                            {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}{' '}
                            {trigger}
                        </EmptyDescription>
                        {children && <EmptyDescription>{children}</EmptyDescription>}
                    </EmptyHeader>
                )}
            </FileInputDropzone>
            {refused.length > 0 && (
                <ul role="alert" className="flex flex-col gap-0.5 text-sm text-destructive">
                    {refused.map(({ file, reasons }) => (
                        <li key={`${file.name}:${file.size}:${file.lastModified}`}>
                            {t(
                                reasons.includes('file-type')
                                    ? 'forms.fields.file_upload.wrong_type'
                                    : 'forms.fields.file_upload.too_many',
                                { label: file.name },
                            )}
                        </li>
                    ))}
                </ul>
            )}
        </FileInput>
    );
}

// MIME types, and extensions with their dot.
export function accepted(types: string[], image: boolean) {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}
