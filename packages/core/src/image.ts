/** @module @internal */

// `@halogenhq/core/image`: what a file field does with a file, whose image it turns, crops and scales first. It brings UI
// SDK's image code, so it is an entry of its own, which only a renderer's file field imports, and the panel's shell
// leaves out.
import type { FormDataConvertible } from '@inertiajs/core';
import { cropImage, type ImageCrop } from '@ui-sdk/core/image';
import type { AspectRatio, FileUpload, UploadTarget } from './contract.gen';
import { sizeProblem } from './files';
import type { FormStore } from './form-store';
import { formatKilobytes } from './format';
import type { Translator } from './i18n';
import { uploadError, uploadFile } from './upload';

export function centeredCrop(width: number, height: number, ratio: AspectRatio): ImageCrop {
    const wanted = ratio.width / ratio.height;
    const cropWidth = Math.min(width, Math.round(height * wanted));
    const cropHeight = Math.min(height, Math.round(cropWidth / wanted));
    return {
        x: Math.floor((width - cropWidth) / 2),
        y: Math.floor((height - cropHeight) / 2),
        width: cropWidth,
        height: cropHeight,
    };
}

// The types that a canvas writes, so that the browser can turn the image upright, crop and scale it.
export function isWritableImage(file: Blob): boolean {
    return ['image/jpeg', 'image/png', 'image/webp'].includes(file.type);
}

export function preparesImages(component: FileUpload): boolean {
    return (
        !!component.image &&
        (!!component.imageEditor ||
            !!component.automaticallyCropTo ||
            component.automaticallyResizeToWidth != null ||
            !!component.imageDimensions ||
            !!component.imageAspectRatio)
    );
}

// The server reads an image's size from its header, without its EXIF orientation, so an image that the field's
// dimensions or shape check is written upright. `crop` is the region that the user chose in the image editor, and the
// field's `automaticallyCropTo` applies about the middle without it. A circle crop leaves its corners transparent, in a
// PNG. A file that the browser doesn't write, such as a GIF or an SVG, uploads as it is.
export async function prepareImage(file: File, component: FileUpload, crop?: ImageCrop): Promise<File> {
    if (!isWritableImage(file) || (!crop && !preparesImages(component))) return file;
    // An image bitmap is upright, as the browser decodes it by its EXIF orientation.
    const bitmap = await createImageBitmap(file);
    const { width, height } = bitmap;
    bitmap.close();
    const region =
        crop ??
        (component.automaticallyCropTo
            ? centeredCrop(width, height, component.automaticallyCropTo)
            : { x: 0, y: 0, width, height });
    const maxWidth = component.automaticallyResizeToWidth;
    const circle = !!crop && !!component.circleCropper;
    const type = circle ? 'image/png' : file.type;
    return cropImage(file, region, {
        type,
        quality: type === 'image/png' ? undefined : 0.92,
        width: maxWidth != null && region.width > maxWidth ? maxWidth : undefined,
        shape: circle ? 'circle' : undefined,
    });
}

// By token, with the name of the file and an image's preview, of the file itself.
const uploaded = new Map<string, { name: string; preview?: string }>();

export function uploadedFile(token: string) {
    return uploaded.get(token);
}

export function forgetUploaded(token: string) {
    const preview = uploaded.get(token)?.preview;
    if (preview) URL.revokeObjectURL(preview);
    uploaded.delete(token);
}

// The files that a file field's value holds: stored ones by path and uploaded ones by token.
export function filesOf(value: unknown): string[] {
    if (Array.isArray(value)) return value.filter((item): item is string => typeof item === 'string');
    return typeof value === 'string' && value !== '' ? [value] : [];
}

type FieldFile = {
    store: FormStore;
    component: FileUpload;
    file: File;
    crop?: ImageCrop;
    panelPath: string;
    target: UploadTarget;
    // The field's path in the form's schema, as `uploadFile` takes it.
    path: string;
    // The field's `createUploadQueue`.
    queue: <T>(task: () => Promise<T>) => Promise<T>;
    locale: string;
    t: Translator;
    // Draws the change that ends the upload, keeping the focus in the field.
    draw: (change: () => void) => void;
};

// Uploads the file, and gives its token to the field where its item is by then. The form holds the upload, so it goes on
// while a step of a wizard hides the field.
export async function uploadToField(upload: FieldFile): Promise<void> {
    const { store, component, file, crop, panelPath, target, path, queue, locale, t, draw } = upload;
    const { name, multiple, appendFiles } = component;
    // A single file takes the place of one that the field refused too.
    if (!multiple)
        for (const { key, error } of store.getSnapshot().uploads[name] ?? []) if (error) store.dropUpload(key);
    const controller = new AbortController();
    const held = store.holdUpload(name, { name: file.name, controller });
    try {
        const prepared = await prepareImage(file, component, crop);
        const problem = sizeProblem(prepared, component);
        if (problem) {
            held.update({ error: t(problem.message, { size: formatKilobytes(problem.size, locale) }) });
            return;
        }
        const token = await queue(() =>
            uploadFile({
                panelPath,
                target,
                field: path,
                file: prepared,
                signal: controller.signal,
                onProgress: (progress) => held.update({ progress }),
            }),
        );
        const preview = prepared.type.startsWith('image/') ? URL.createObjectURL(prepared) : undefined;
        uploaded.set(token, { name: file.name, preview });
        const add = (value: unknown): FormDataConvertible => {
            if (!multiple) return token;
            return appendFiles ? [...filesOf(value), token] : [token, ...filesOf(value)];
        };
        draw(() => held.finish(add));
    } catch (failure) {
        if (!controller.signal.aborted) {
            held.update({ error: uploadError(failure) ?? t('forms.fields.file_upload.failed') });
        }
    }
}
