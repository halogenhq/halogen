/** @module @internal */

import type { PageHeading } from './contract.gen';
import type { LayoutProps } from './types';

// A page without breadcrumbs gets the one that its heading names. A title that it names heads the page too.
export function withHeading<Node>(layout: LayoutProps<Node>, heading?: PageHeading | null): LayoutProps<Node> {
    if (!heading) return layout;
    const { title, subheading, breadcrumb } = heading;
    return {
        ...layout,
        title: title ?? layout.title,
        heading: heading.heading ?? (title == null ? layout.heading : undefined),
        description: subheading ?? layout.description,
        breadcrumbs: breadcrumb
            ? [...(layout.breadcrumbs ?? []).slice(0, -1), { title: breadcrumb }]
            : layout.breadcrumbs,
    };
}
