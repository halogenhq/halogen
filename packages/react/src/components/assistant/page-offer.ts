import {
    recordKey,
    recordTitle,
    type RecordKey,
    type Resource,
    type ResourceRecord,
    type SavedScreen,
} from '@halogenhq/core';
import { offerContext, offerOf, sharedPlace } from '@halogenhq/core/assistant-context';
import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';

type PageProps = { resource?: Resource; record?: ResourceRecord; saved?: SavedScreen };

// The page's own reference, which a message shares until the user takes it off: a list as it is filtered and sorted,
// a record, or a saved screen, and nothing of a resource that isn't open to the assistant. The table offers its selection, and the form its values.
export function usePageOffer() {
    const { component, props } = usePage<PageProps>();
    const { resource, record, saved: screen } = props;
    const key: RecordKey | undefined = resource && record ? recordKey(resource, record) : undefined;
    const { slug, openToAi } = resource ?? {};
    // A chip names what it shares as the page does: the list by its navigation label, a record by its title.
    const label = resource
        ? component === 'Halogen/Resources/Index'
            ? resource.navigationLabel
            : record && recordTitle(resource, record)
        : screen?.title;
    useEffect(() => {
        const place = slug ? sharedPlace({ slug, openToAi }) : undefined;
        const offer = offerOf(component, place, key, label, screen);
        if (offer) return offerContext(offer);
    }, [component, slug, openToAi, key, label, screen]);
}
