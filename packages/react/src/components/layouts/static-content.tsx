import { unreachable, type StaticContent } from '@halogenhq/core';
import { CalloutView } from '@/components/layouts/callout';
import { EmptyStateView, IconView, ImageView, TextView, UnorderedListView } from '@/components/layouts/content';

export function StaticContentView({ component }: { component: StaticContent }) {
    switch (component.component) {
        case 'Callout':
            return <CalloutView component={component} />;
        case 'EmptyState':
            return <EmptyStateView component={component} />;
        case 'Text':
            return <TextView component={component} />;
        case 'Icon':
            return <IconView component={component} />;
        case 'Image':
            return <ImageView component={component} />;
        case 'UnorderedList':
            return <UnorderedListView component={component} />;
        default:
            return unreachable(component);
    }
}
