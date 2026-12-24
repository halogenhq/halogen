import { recordKey, recordTitle, type Resource, type ResourceRecord, type SavedScreen } from '@halogenhq/core';
import { offerContext } from '@halogenhq/core/assistant-context';
import { usePage } from '@inertiajs/vue3';
import { computed, watchPostEffect } from 'vue';

type PageProps = { resource?: Resource; record?: ResourceRecord; saved?: SavedScreen };

// The page's own reference, which a message shares until the user takes it off: a list as it is filtered and sorted,
// a record, or a saved screen. The table offers its selection, and the form its values.
export function usePageOffer() {
    const page = usePage<PageProps>();
    const component = computed(() => page.component);
    const screen = computed(() => page.props.saved);
    const slug = computed(() => page.props.resource?.slug);
    const key = computed(() => {
        const { resource, record } = page.props;
        return resource && record ? recordKey(resource, record) : undefined;
    });
    // A chip names what it shares as the page does: the list by its navigation label, a record by its title.
    const label = computed(() => {
        const { resource, record } = page.props;
        if (!resource) return screen.value?.title;
        if (component.value === 'Halogen/Resources/Index') return resource.navigationLabel;
        return record && recordTitle(resource, record);
    });
    watchPostEffect((onCleanup) => {
        const offer = offerOf(component.value, slug.value, key.value, label.value, screen.value);
        if (offer) onCleanup(offerContext(offer));
    });
}

function offerOf(
    component: string,
    resource: string | undefined,
    key: string | undefined,
    label: string | undefined,
    screen: SavedScreen | undefined,
): Parameters<typeof offerContext>[0] | undefined {
    if (!label) return undefined;
    if (component === 'Halogen/Resources/Index' && resource) {
        return {
            type: 'list',
            resource,
            label,
            read: () => ({ type: 'list', resource, query: window.location.search.slice(1) }),
        };
    }
    if ((component === 'Halogen/Resources/Edit' || component === 'Halogen/Resources/View') && resource && key) {
        return { type: 'record', resource, key, label, read: () => ({ type: 'record', resource, key }) };
    }
    if (component === 'Halogen/Screens/Show' && screen) {
        return { type: 'screen', key: screen.id, label, read: () => ({ type: 'screen', id: screen.id }) };
    }
    return undefined;
}
