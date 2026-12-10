import { cn } from 'cn';
import { UploadIcon } from 'lucide-react';
import { useRef, useState, type ClipboardEvent, type DragEvent, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

type DropZoneProps = {
    /** The id of the browse button, which the field's label names. */
    id: string;
    /** The file input's name. */
    name: string;
    multiple: boolean;
    /** The file picker's `accept` (see `accepted`). */
    accept?: string;
    invalid?: boolean;
    ariaDescribedBy?: string;
    /** Whether a file pasted while the zone holds the focus counts as dropped. */
    pastes?: boolean;
    onBlur?: () => void;
    /** Called with the files that the user dropped, pasted or picked, one at most without `multiple`. */
    onFiles: (files: File[]) => void;
    className?: string;
    /** What the zone says below its call to drop, such as the largest size. */
    children?: ReactNode;
};

/**
 * A zone that takes files: dropped on it, pasted into it while its browse button has the focus, or picked through the
 * browse button's file picker. It hands them to `onFiles` and uploads nothing itself, so any field that takes files can
 * use it.
 */
export function FileDropZone({
    id,
    name,
    multiple,
    accept,
    invalid,
    ariaDescribedBy,
    pastes = true,
    onBlur,
    onFiles,
    className,
    children,
}: DropZoneProps) {
    const t = useTranslator();
    const input = useRef<HTMLInputElement>(null);
    const [dragging, setDragging] = useState(false);
    const take = (files: FileList | null | undefined) => {
        const chosen = Array.from(files ?? []);
        if (chosen.length > 0) onFiles(multiple ? chosen : chosen.slice(0, 1));
    };
    const onDrop = (event: DragEvent) => {
        event.preventDefault();
        setDragging(false);
        take(event.dataTransfer.files);
    };
    const onPaste = (event: ClipboardEvent) => {
        if (!pastes || event.clipboardData.files.length === 0) return;
        event.preventDefault();
        take(event.clipboardData.files);
    };
    return (
        <div
            onDragOver={(event) => {
                event.preventDefault();
                setDragging(true);
            }}
            onDragLeave={() => setDragging(false)}
            onDrop={onDrop}
            onPaste={onPaste}
            className={cn(
                'flex flex-col items-center gap-1 rounded-lg border border-dashed p-6 text-center text-sm text-muted-foreground',
                dragging && 'border-primary bg-primary/5',
                invalid && 'border-destructive',
                className,
            )}
        >
            <UploadIcon aria-hidden="true" className="size-5" />
            <p>
                {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}{' '}
                <Button
                    id={id}
                    type="button"
                    variant="link"
                    className="h-auto p-0 text-primary-text"
                    aria-invalid={invalid}
                    aria-describedby={ariaDescribedBy}
                    onClick={() => input.current?.click()}
                    onBlur={onBlur}
                >
                    {t('forms.fields.file_upload.browse')}
                </Button>
            </p>
            {children}
            <input
                ref={input}
                type="file"
                hidden
                tabIndex={-1}
                name={name}
                multiple={multiple}
                accept={accept}
                onChange={(event) => {
                    take(event.target.files);
                    event.target.value = '';
                }}
            />
        </div>
    );
}

/** The picker's `accept`: the field's MIME types, and its extensions with their dot, or any image. */
export function accepted(types: string[], image: boolean) {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}
