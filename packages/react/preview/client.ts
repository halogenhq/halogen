import { isScene, type Scene } from '@halogenhq/conformance/scene';
import type { ActionModal, SelectOption } from '@halogenhq/core';
import { HttpNetworkError, type HttpClient } from '@inertiajs/core';
import { actionsOf } from '@/components/actions/action-group-menu';

/** A docs page's preview: the scene that its sample emits, and the options that its selects search, by field. */
export type DocsPreview = Scene & { options?: Record<string, SelectOption[]> };

export function previewClient(scene: DocsPreview): HttpClient {
    return {
        async request({ url, params, headers }) {
            if (isScene(scene, 'action') && headers?.['X-Inertia-Partial-Data'] === 'actionModal') {
                const query = new URL(url, window.location.href).searchParams;
                const action = actionsOf(scene.actions).find((item) => item.name === query.get('action'));
                if (action?.extraFooterActions?.length) {
                    const actionModal: ActionModal = {
                        footerActions: Object.fromEntries(action.extraFooterActions.map(({ name }) => [name, {}])),
                    };
                    return { status: 200, headers: {}, data: JSON.stringify({ props: { actionModal } }) };
                }
            }
            const field = /\/fields\/([^/]+)\/options$/.exec(url)?.[1];
            const options = field ? scene.options?.[decodeURIComponent(field)] : undefined;
            if (!options) throw new HttpNetworkError('A preview has no server', url);
            const search = String(params?.search ?? '').toLowerCase();
            const found = options.filter((option) => option.label.toLowerCase().includes(search));
            return { status: 200, headers: {}, data: JSON.stringify(found) };
        },
    };
}
