import { listOf, type RecordNavigation as Neighbours, type Resource } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RecordNeighbours = lazyExport(chunks.recordNeighbours, 'RecordNeighbours');

const placeholder = <Skeleton aria-hidden className="h-control w-22 @lg:w-36" />;

// The records before and after the page's in the list that the user came from, on the same page of theirs, and the
// record's place in it. A page that was opened from elsewhere has none. It ends the header's actions, where the links
// stay under the pointer from one record to the next, whose actions may differ.
export function RecordNavigation({ resource, page }: { resource: Resource; page: 'view' | 'edit' }) {
    const { url, props } = usePage<{ recordNavigation?: Neighbours | null }>();
    const list = listOf(url);
    if (list === undefined || resource.withoutRecordNavigation) return null;
    // Without neighbours it would still take the gap between the header's actions.
    return (
        <div className="ms-auto shrink-0 empty:hidden">
            <WhenShown prop="recordNavigation" eager fallback={placeholder}>
                {props.recordNavigation && (
                    <Suspense fallback={placeholder}>
                        <RecordNeighbours
                            neighbours={props.recordNavigation}
                            resource={resource}
                            page={page}
                            list={list}
                        />
                    </Suspense>
                )}
            </WhenShown>
        </div>
    );
}
