import type { RecordView as View } from '@halogenhq/core';
import { InfolistRenderer } from '@/components/infolist-renderer';

// Takes the place of the panel's in the card, whose records always come with an infolist, so that no form control comes
// with it.
export function RecordView({ resource, record, entryUrls }: View & { fillsPage?: boolean }) {
    return resource.infolist && <InfolistRenderer infolist={resource.infolist} record={record} entryUrls={entryUrls} />;
}
