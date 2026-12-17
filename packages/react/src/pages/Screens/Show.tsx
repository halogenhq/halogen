import type { ScreensShowProps, SharedProps } from '@halogenhq/core';
import AppLayout from '@/layouts/app-layout';
import type { PageLayout } from '@/types';

type Props = ScreensShowProps;

export default function Show({ view }: Props) {
    return view.description ? <p className="text-sm text-muted-foreground">{view.description}</p> : null;
}

Show.layout = ({ view }: Props & SharedProps): PageLayout => [AppLayout, { title: view.title }];
