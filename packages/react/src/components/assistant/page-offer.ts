import {
    recordKey,
    recordTitle,
    type RecordKey,
    type Resource,
    type ResourceRecord,
    type SavedScreen,
} from '@halogenhq/core';
import { offerContext, sharedPlace } from '@halogenhq/core/assistant-context';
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
        if (!label) return;
        const place = slug && sharedPlace({ slug, openToAi });
        if (component === 'Halogen/Resources/Index' && place)
            return offerContext({
                type: 'list',
                resource: place.resource,
                label,
                read: () => ({ type: 'list', ...place, query: window.location.search.slice(1) }),
            });
        if ((component === 'Halogen/Resources/Edit' || component === 'Halogen/Resources/View') && place && key)
            return offerContext({
                type: 'record',
                resource: place.resource,
                key,
                label,
                read: () => ({ type: 'record', ...place, key }),
            });
        if (component === 'Halogen/Screens/Show' && screen)
            return offerContext({
                type: 'screen',
                key: screen.id,
                label,
                read: () => ({ type: 'screen', id: screen.id }),
            });
    }, [component, slug, openToAi, key, label, screen]);
}
