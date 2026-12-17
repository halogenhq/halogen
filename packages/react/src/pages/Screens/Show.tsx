import type { ScreensShowProps, SharedProps } from '@halogenhq/core';
import { ScreenActions } from '@/components/screens/screen-actions';
import { ScreenView } from '@/components/screens/screen-view';
import AppLayout from '@/layouts/app-layout';
import type { PageLayout } from '@/types';

type Props = ScreensShowProps;

// A saved screen, or one of a conversation that nobody saved, resolved for the viewer.
export default function Show({ view }: Props) {
    return <ScreenView view={view} heading="h2" />;
}

Show.layout = ({ view, saved, source }: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: view.title,
        description: view.description,
        actions: <ScreenActions saved={saved} source={source} />,
    },
];
