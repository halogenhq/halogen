import { isScene, type Scene } from '@halogenhq/conformance/scene';
import type { ActionModal, IconNodes, IconOptions, SelectOption } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { HttpNetworkError, type HttpClient } from '@inertiajs/core';

// A docs page's preview: the scene that its sample emits, and the options that its selects search and the drawings of the
// icons that its icon pickers offer, by field.
export type DocsPreview = Scene & { options?: Record<string, SelectOption[] | IconNodes> };

export function previewClient(scene: DocsPreview): HttpClient {
    return {
        async request({ url, params }) {
            if (isScene(scene, 'action') && url.endsWith('/action-modal')) {
                const action = actionsOf(scene.actions).find((item) => item.name === params?.action);
                if (action?.extraFooterActions?.length) {
                    const modal: ActionModal = {
                        footerActions: Object.fromEntries(action.extraFooterActions.map(({ name }) => [name, {}])),
                    };
                    return { status: 200, headers: {}, data: JSON.stringify(modal) };
                }
            }
            const field = /\/fields\/([^/]+)\/options$/.exec(url)?.[1];
            const options = field ? scene.options?.[decodeURIComponent(field)] : undefined;
            if (!options) throw new HttpNetworkError('A preview has no server', url);
            const search = String(params?.search ?? '').toLowerCase();
            if (!Array.isArray(options)) {
                const icons = Object.keys(options).filter((icon) => icon.includes(search)) as IconOptions['icons'];
                const answer: IconOptions = { icons, iconNodes: options, total: icons.length, hasMore: false };
                return { status: 200, headers: {}, data: JSON.stringify(answer) };
            }
            const found = options.filter((option) => option.label.toLowerCase().includes(search));
            return { status: 200, headers: {}, data: JSON.stringify(found) };
        },
    };
}
