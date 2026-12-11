import type { PageHeading } from './contract.gen';
import type { LayoutProps } from './types';

/**
 * The layout of a resource's page as the resource's `page_heading` changes it: each of the title, the heading, the
 * line under it and the last breadcrumb that the heading sets. A page without breadcrumbs gets the one it names.
 */
export function withHeading<Node>(layout: LayoutProps<Node>, heading?: PageHeading | null): LayoutProps<Node> {
    if (!heading) return layout;
    const { title, subheading, breadcrumb } = heading;
    return {
        ...layout,
        title: title ?? layout.title,
        heading: heading.heading ?? undefined,
        description: subheading ?? layout.description,
        breadcrumbs: breadcrumb
            ? [...(layout.breadcrumbs ?? []).slice(0, -1), { title: breadcrumb }]
            : layout.breadcrumbs,
    };
}
