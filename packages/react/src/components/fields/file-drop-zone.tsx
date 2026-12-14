import { FileInput, FileInputDropzone, FileInputTrigger, type FileRejection } from '@ui-sdk/react/file-input';
import { UploadIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type DropZoneProps = {
    /** The id of the browse button, which the field's label names, so a press on the label opens the picker. */
    id: string;
    multiple: boolean;
    /** The types the field takes (see `accepted`), which File Input checks each file against. */
    accept?: string;
    /** How many more files the field takes: File Input takes the first ones and refuses the rest. */
    room: number;
    /** Whether a file the zone takes replaces the one the field holds, which a smaller zone with its own button says. */
    replacing?: boolean;
    invalid?: boolean;
    ariaDescribedBy?: string;
    /** Whether a file pasted while the focus is in the zone counts as dropped. */
    pastes?: boolean;
    onBlur?: () => void;
    /** Called with the files that the user dropped, pasted or picked and that File Input accepted. */
    onFiles: (files: File[]) => void;
    className?: string;
    /** What the zone says below its call to drop, such as the largest size. */
    children?: ReactNode;
};

/** File Input holds no file of its own: the field keeps tokens, so each accepted file goes to `onFiles` at once. */
const NO_FILES: File[] = [];

/**
 * UI SDK's File Input as a zone that takes files: dropped on it, pasted while the focus is in it, or picked through its
 * browse button, which the field's label names. File Input checks their types and count and announces what it took,
 * in the panel's language; the zone says why it refused a file, and hands the rest to `onFiles`. It uploads nothing
 * itself, which File Input leaves to the application, so any field that takes files can use it.
 */
export function FileDropZone({
    id,
    multiple,
    accept,
    room,
    replacing,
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
    const trigger = (
        <FileInputTrigger
            id={id}
            aria-invalid={invalid}
            aria-describedby={ariaDescribedBy}
            onBlur={onBlur}
            render={
                replacing ? (
                    <Button type="button" variant="outline" size="sm" className={cn('h-control-sm', controlSurface)} />
                ) : (
                    <Button type="button" variant="link" className="h-auto p-0 text-primary-text" />
                )
            }
        >
            {t(replacing ? 'forms.fields.file_upload.replace' : 'forms.fields.file_upload.browse')}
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
                className={cn(
                    'rounded-lg border border-dashed text-sm text-muted-foreground data-dragging:border-primary data-dragging:bg-primary/5 data-drag-reject:border-destructive data-drag-reject:bg-destructive/5',
                    replacing
                        ? 'flex flex-wrap items-center gap-2 p-2'
                        : 'flex flex-col items-center gap-1 p-6 text-center',
                    invalid && 'border-destructive',
                )}
            >
                {replacing ? (
                    <>
                        {trigger}
                        <span>{t('forms.fields.file_upload.drop_replace')}</span>
                    </>
                ) : (
                    <>
                        <UploadIcon aria-hidden="true" className="size-5" />
                        <p>
                            {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}{' '}
                            {trigger}
                        </p>
                    </>
                )}
                {children}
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

/** The picker's `accept`: the field's MIME types, and its extensions with their dot, or any image. */
export function accepted(types: string[], image: boolean) {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}
