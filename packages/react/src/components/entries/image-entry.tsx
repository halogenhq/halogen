import type { ImageEntry } from '@halogenhq/core';
import { ImageValue, NARROW_VALUES } from '@/components/columns/image-column';
import { cn } from '@/lib/cn';

export function ImageEntryContent({ component, value }: { component: ImageEntry; value: unknown }) {
    return (
        <div className={cn('flex text-sm', NARROW_VALUES)}>
            <ImageValue format={component} value={value} size={128} captions placeholder={component.placeholder} />
        </div>
    );
}
