import { colorClass, type AspectRatio, type FileUpload } from '@halogenhq/core';
import {
    ImageCropper,
    ImageCropperFlip,
    ImageCropperHandle,
    ImageCropperImage,
    ImageCropperRotate,
    ImageCropperSelection,
    ImageCropperViewport,
    ImageCropperZoom,
    type ImageCrop,
    type ImageCropperHandlePosition,
} from '@ui-sdk/react/image-cropper';
import { FlipHorizontal2Icon, FlipVertical2Icon, RotateCwIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { DialogContent } from '@/components/patterns/dialog';
import { Button } from '@/components/ui/button';
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    /** The image that the user picked, which the editor shows. */
    file: File;
    component: FileUpload;
    /** Called once with the crop that the user saved, or `null` when they skip the image. */
    onDone: (crop: ImageCrop | null) => void;
};

const HANDLES = [
    ['nw', 'forms.fields.file_upload.editor.top_left'],
    ['ne', 'forms.fields.file_upload.editor.top_right'],
    ['se', 'forms.fields.file_upload.editor.bottom_right'],
    ['sw', 'forms.fields.file_upload.editor.bottom_left'],
] as const satisfies readonly (readonly [ImageCropperHandlePosition, string])[];

const SQUARE: AspectRatio = { width: 1, height: 1 };

/**
 * The image editor of a file upload's `imageEditor`, in a dialog, on UI SDK's image cropper: the user moves and
 * resizes the crop, or with `circleCropper`, pans and zooms the image under a round frame, turns and flips it, and
 * saves the crop, which `prepareImage` then cuts out of the image before it uploads. The crop keeps the shape chosen
 * among `imageEditorAspectRatios`, or else the field's `imageAspectRatio`, or else it is free, and it is never smaller
 * than the field's `imageDimensions` allow. Closing the dialog skips the image, which then doesn't upload.
 */
export function ImageEditor({ file, component, onDone }: Props) {
    const t = useTranslator();
    const [src, setSrc] = useState<string>();
    const ratios = component.imageEditorAspectRatios ?? [];
    const fixed = component.imageAspectRatio ?? (component.circleCropper ? SQUARE : undefined);
    const [ratio, setRatio] = useState<AspectRatio | undefined>(ratios[0] ?? fixed);
    const [crop, setCrop] = useState<ImageCrop>();
    const frame = !!component.circleCropper;

    useEffect(() => {
        const url = URL.createObjectURL(file);
        setSrc(url);
        return () => URL.revokeObjectURL(url);
    }, [file]);

    const key = (aspect: AspectRatio) => `${aspect.width}:${aspect.height}`;

    return (
        <Dialog open onOpenChange={(open) => !open && onDone(null)}>
            <DialogContent className="responsive-dialog modal sm:max-w-2xl">
                <DialogHeader className="pe-8">
                    <DialogTitle>{t('forms.fields.file_upload.editor.title', { label: file.name })}</DialogTitle>
                    <DialogDescription>
                        {t(
                            frame
                                ? 'forms.fields.file_upload.editor.description_frame'
                                : 'forms.fields.file_upload.editor.description',
                        )}
                    </DialogDescription>
                </DialogHeader>
                {ratios.length > 1 && (
                    <ToggleGroup
                        value={ratio ? [key(ratio)] : []}
                        onValueChange={(next: string[]) => {
                            const chosen = ratios.find((candidate) => next.includes(key(candidate)));
                            if (chosen) setRatio(chosen);
                        }}
                        variant="outline"
                        size="sm"
                        aria-label={t('forms.fields.file_upload.editor.ratios')}
                    >
                        {ratios.map((candidate) => (
                            <ToggleGroupItem key={key(candidate)} value={key(candidate)}>
                                {key(candidate)}
                            </ToggleGroupItem>
                        ))}
                    </ToggleGroup>
                )}
                {src && (
                    <ImageCropper
                        aria-label={t('forms.fields.file_upload.editor.image')}
                        src={src}
                        mode={frame ? 'frame' : 'box'}
                        shape={frame ? 'circle' : 'rectangle'}
                        aspectRatio={ratio ? ratio.width / ratio.height : undefined}
                        minWidth={component.imageDimensions?.minWidth ?? undefined}
                        minHeight={component.imageDimensions?.minHeight ?? undefined}
                        maxZoom={4}
                        crop={crop}
                        onCropChange={setCrop}
                        className="flex flex-col gap-3"
                    >
                        {({ loading, error }) => (
                            <>
                                <ImageCropperViewport
                                    className={cn(
                                        'mx-auto max-h-cropper w-full touch-none overflow-hidden rounded-md bg-muted',
                                        frame ? 'aspect-square max-w-sm' : 'aspect-(--image-cropper-aspect-ratio)',
                                    )}
                                >
                                    <ImageCropperImage alt="" className="select-none" />
                                    <ImageCropperSelection
                                        aria-label={t('forms.fields.file_upload.editor.selection')}
                                        className="shadow-scrim outline-2 outline-background focus-visible:outline-ring data-[shape=circle]:rounded-full"
                                    />
                                    {!frame &&
                                        HANDLES.map(([position, label]) => (
                                            <ImageCropperHandle
                                                key={position}
                                                position={position}
                                                aria-label={t(label)}
                                                className="size-4 -translate-1/2 rounded-full border-2 border-background bg-primary outline-none focus-visible:ring-3 focus-visible:ring-ring/50 pointer-coarse:size-6"
                                            />
                                        ))}
                                </ImageCropperViewport>
                                {loading && !error && (
                                    <p role="status" className="text-sm text-muted-foreground">
                                        {t('forms.fields.file_upload.editor.loading')}
                                    </p>
                                )}
                                {error && (
                                    <p role="alert" className="text-sm text-destructive">
                                        {t('forms.fields.file_upload.editor.failed')}
                                    </p>
                                )}
                                <div className="flex flex-wrap items-center gap-2">
                                    {frame && (
                                        <ImageCropperZoom
                                            aria-label={t('forms.fields.file_upload.editor.zoom')}
                                            className="me-auto w-40 accent-primary"
                                        />
                                    )}
                                    <ImageCropperRotate
                                        render={
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="sm"
                                                className={cn('h-control-sm', controlSurface)}
                                            />
                                        }
                                    >
                                        <RotateCwIcon aria-hidden="true" />
                                        {t('forms.fields.file_upload.editor.rotate')}
                                    </ImageCropperRotate>
                                    <ImageCropperFlip
                                        render={
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="sm"
                                                className={cn('h-control-sm', controlSurface)}
                                            />
                                        }
                                    >
                                        <FlipHorizontal2Icon aria-hidden="true" />
                                        {t('forms.fields.file_upload.editor.flip')}
                                    </ImageCropperFlip>
                                    <ImageCropperFlip
                                        direction="vertical"
                                        render={
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="sm"
                                                className={cn('h-control-sm', controlSurface)}
                                            />
                                        }
                                    >
                                        <FlipVertical2Icon aria-hidden="true" />
                                        {t('forms.fields.file_upload.editor.flip_vertical')}
                                    </ImageCropperFlip>
                                </div>
                            </>
                        )}
                    </ImageCropper>
                )}
                <DialogFooter>
                    <Button
                        type="button"
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => onDone(null)}
                    >
                        {t('forms.fields.file_upload.editor.cancel')}
                    </Button>
                    <Button
                        type="button"
                        className={cn('h-control', colorClass('primary', 'solid'))}
                        disabled={!crop}
                        onClick={() => crop && onDone(crop)}
                    >
                        {t('forms.fields.file_upload.editor.save')}
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    );
}
