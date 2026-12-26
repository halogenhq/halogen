import { recordKey, recordTitle, type Resource, type ResourceRecord, type SavedScreen } from '@halogenhq/core';
import { offerContext, sharedPlace } from '@halogenhq/core/assistant-context';
import { usePage } from '@inertiajs/svelte';
import { untrack } from 'svelte';

type PageProps = { resource?: Resource; record?: ResourceRecord; saved?: SavedScreen };

// The page's own reference, which a message shares until the user takes it off: a list as it is filtered and sorted,
// a record, or a saved screen, and nothing of a resource that isn't open to the assistant. The table offers its selection, and the form its values.
export function usePageOffer() {
    const page = usePage<PageProps>();
    const component = $derived(page.component);
    const screen = $derived(page.props.saved);
    const slug = $derived(page.props.resource?.slug);
    const openToAi = $derived(page.props.resource?.openToAi);
    const key = $derived.by(() => {
        const { resource, record } = page.props;
        return resource && record ? recordKey(resource, record) : undefined;
    });
    // A chip names what it shares as the page does: the list by its navigation label, a record by its title.
    const label = $derived.by(() => {
        const { resource, record } = page.props;
        if (!resource) return screen?.title;
        if (component === 'Halogen/Resources/Index') return resource.navigationLabel;
        return record && recordTitle(resource, record);
    });
    $effect(() => {
        const place = slug ? sharedPlace({ slug, openToAi }) : undefined;
        const offer = offerOf(component, place, key, label, screen);
        return offer && untrack(() => offerContext(offer));
    });
}

function offerOf(
    component: string,
    place: ReturnType<typeof sharedPlace>,
    key: string | undefined,
    label: string | undefined,
    screen: SavedScreen | undefined,
): Parameters<typeof offerContext>[0] | undefined {
    if (!label) return undefined;
    if (component === 'Halogen/Resources/Index' && place) {
        return {
            type: 'list',
            resource: place.resource,
            label,
            read: () => ({ type: 'list', ...place, query: window.location.search.slice(1) }),
        };
    }
    if ((component === 'Halogen/Resources/Edit' || component === 'Halogen/Resources/View') && place && key) {
        return {
            type: 'record',
            resource: place.resource,
            key,
            label,
            read: () => ({ type: 'record', ...place, key }),
        };
    }
    if (component === 'Halogen/Screens/Show' && screen) {
        return { type: 'screen', key: screen.id, label, read: () => ({ type: 'screen', id: screen.id }) };
    }
    return undefined;
}
