// `@halogenhq/core/image`: what the browser does to an image before a file field uploads it. It brings UI SDK's image
// code, so it is an entry of its own, which only a renderer's file field imports, and the panel's shell leaves out.
import { cropImage, type ImageCrop } from '@ui-sdk/core/image';
import type { AspectRatio, FileUpload } from './contract.gen';

/** The largest region of `ratio` in the middle of an image of `width` by `height` pixels. */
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

/** Whether the browser writes `file` again, and so can turn it upright, crop and scale it: a JPEG, PNG or WebP image. */
export function isWritableImage(file: Blob): boolean {
    return ['image/jpeg', 'image/png', 'image/webp'].includes(file.type);
}

/** Whether the browser prepares an image for `component` before it uploads (see `prepareImage`). */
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

/**
 * The image that uploads in place of `file` for `component`: turned upright by its EXIF orientation, cut to `crop`,
 * the region that the user chose in the image editor, or else to the field's `automaticallyCropTo` about its middle,
 * and scaled down to `automaticallyResizeToWidth`. The server reads an image's size from its header, without its
 * orientation, so an image that the field's dimensions or shape check is written upright too. A circle crop leaves its
 * corners transparent, in a PNG. Any other file, and an image that the browser doesn't write, such as a GIF or an SVG,
 * uploads as it is.
 */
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
