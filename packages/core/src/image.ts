/** @module @internal */

// `@halogenhq/core/image`: what the browser does to an image before a file field uploads it. It brings UI SDK's image
// code, so it is an entry of its own, which only a renderer's file field imports, and the panel's shell leaves out.
import { cropImage, type ImageCrop } from '@ui-sdk/core/image';
import type { AspectRatio, FileUpload } from './contract.gen';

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
