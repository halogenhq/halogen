import type { PageProps } from '@inertiajs/core';
import { Link, type InertiaLinkProps } from '@inertiajs/react';

/**
 * A link to a resource's create page that paints the empty form at once, as an instant visit: the page renders from
 * the shared props and the resource's schema, which the browser keeps as a `once` prop, while the server answers with
 * the rest, such as the labels of the selects' defaults. The form's state outlives the response, so nothing typed in
 * the meantime is lost.
 */
export function CreateLink(props: Omit<InertiaLinkProps, 'component' | 'pageProps'>) {
    return <Link {...props} component="Halogen/Resources/Create" pageProps={createPageProps} />;
}

function createPageProps(props: PageProps, shared: Partial<PageProps>) {
    return { ...shared, resource: props.resource };
}
