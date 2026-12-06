import type { ImageEntry } from '@halogenhq/core';
import { ImageValue } from '@/components/columns/image-column';

/**
 * The image at the value's URL, or the images of a list, as an image column shows them (see `ImageColumnCell`) but
 * 128 pixels high by default. Without one it shows the image at `defaultUrl`, or else its `placeholder`.
 */
export function ImageEntryContent({ component, value }: { component: ImageEntry; value: unknown }) {
    return (
        <div className="flex text-sm">
            <ImageValue format={component} value={value} size={128} placeholder={component.placeholder} />
        </div>
    );
}
