import { isWriting } from '@halogenhq/core';
import type { PageProps } from '@inertiajs/core';
import { Link, router, type InertiaLinkProps } from '@inertiajs/react';

/**
 * A link to a resource's create page that paints the empty form at once, as an instant visit: the page renders from
 * the shared props and the resource's schema, which the browser keeps as a `once` prop, while the server answers with
 * the rest, such as the header's actions and the labels of the selects' defaults. The form's state outlives the
 * response, so nothing typed in the meantime is lost.
 *
 * The visit leaves the page's background reloads behind (a list's tab counts, the navigation's badges, a widget's
 * data), as a visit that the server answers does once it lands: in Inertia 3.11 one that answers while the instant
 * page resolves its component takes the page over, and the form then shows only once the server answers. A write in
 * flight is never cancelled, and the background reloads wait for it anyway (`isWriting`).
 */
export function CreateLink({ onBefore, ...props }: Omit<InertiaLinkProps, 'component' | 'pageProps'>) {
    return (
        <Link
            {...props}
            component="Halogen/Resources/Create"
            pageProps={createPageProps}
            onBefore={(visit) => {
                if (onBefore?.(visit) === false) return false;
                if (isWriting()) return;
                router.cancelAll({ sync: false, prefetch: false });
                holdBackgroundReloads();
            }}
        />
    );
}

// A background reload that the leaving page starts while the instant page resolves its component, such as a widget's
// that comes into view after the click, would take the page over as one in flight would. The page's request, which
// starts once the instant page is in, lets them run again.
function holdBackgroundReloads() {
    const refuse = router.on('before', ({ detail: { visit } }) => !visit.async || visit.prefetch);
    const release = router.on('start', ({ detail: { visit } }) => {
        if (visit.async) return;
        refuse();
        release();
    });
}

/** The instant page's props: the header and the form's actions stay empty until the server says what they are. */
function createPageProps(props: PageProps, shared: Partial<PageProps>) {
    return { ...shared, resource: props.resource, formActions: {}, headerActions: [], actionStates: {} };
}
