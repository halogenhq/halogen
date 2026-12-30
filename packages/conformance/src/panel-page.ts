import type { NavigationGroup, Resource } from '@halogenhq/core';
import { afterEach } from 'vitest';
import { recordVisits, server, stage } from './harness';
import { posts, records } from './posts';
import type { Mount, ResourcePageScene } from './scene';

// The newsroom's desk, with Categories under Posts.
export const newsroom: NavigationGroup = {
    label: 'Newsroom',
    items: [
        {
            label: 'Articles',
            url: '/admin/posts',
            icon: 'newspaper',
            activePattern: '/admin/posts*',
            children: [{ label: 'Categories', url: '/admin/categories', activePattern: '/admin/categories*' }],
        },
        { label: 'Comments', url: '/admin/comments', icon: 'message-square', activePattern: '/admin/comments*' },
    ],
};
export const member = { id: 1, name: 'Linh Tran', email: 'linh@example.com' };

type Shown = {
    page?: ResourcePageScene['resourcePage'];
    url?: string;
    user?: typeof member | null;
    // What the page has over the props that its scene gives it.
    props?: object;
} & Partial<Pick<ResourcePageScene, 'record' | 'records' | 'headerActions'>> & { resource?: Partial<Resource> };

// Registers the hooks of the pages that the panel's suites show, whose server answers what `answers` says.
export function panelPage(mount: Mount) {
    const scene = stage(mount);
    const visits = recordVisits();
    const { requests, answers, holds } = server();

    afterEach(() => {
        localStorage.clear();
        document.cookie = 'sidebar_state=; max-age=0; path=/';
    });

    return {
        ...scene,
        visits,
        requests,
        answers,
        holds,
        draw: scene.show,
        // A resource's page in the panel that `panel` adds to, in place of the page before it.
        async show(panel: object = {}, { page = 'index', url, user = null, props, resource, ...shown }: Shown = {}) {
            await scene.clear();
            const shell = { withoutNavigation: false, withoutTopbar: false, navigation: [newsroom], sidebar: {} };
            await scene.show({
                resourcePage: page,
                resource: { ...posts, infolist: { columns: {}, components: [] }, ...resource } as unknown as Resource,
                headerActions: [],
                ...(page === 'index' ? { records } : { record: records[0] }),
                ...shown,
                props: { page: { panel: { ...shell, ...panel }, auth: { user }, ...(url && { url }), ...props } },
            });
        },
    };
}
