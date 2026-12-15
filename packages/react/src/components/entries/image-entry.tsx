import type { ImageEntry } from '@halogenhq/core';
import { ImageValue } from '@/components/columns/image-column';

export function ImageEntryContent({ component, value }: { component: ImageEntry; value: unknown }) {
    return (
        <div className="flex text-sm">
            <ImageValue format={component} value={value} size={128} placeholder={component.placeholder} />
        </div>
    );
}
