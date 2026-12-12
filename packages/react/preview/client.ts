import type { Scene } from '@halogenhq/conformance';
import type { ActionModal, SelectOption } from '@halogenhq/core';
import { HttpNetworkError, type HttpClient } from '@inertiajs/core';
import { actionsOf } from '@/components/actions/action-group-menu';

export type PreviewScene = Scene & { options?: Record<string, SelectOption[]> };

export function previewClient(scene: PreviewScene): HttpClient {
    return {
        async request({ url, params, headers }) {
            if ('actions' in scene && headers?.['X-Inertia-Partial-Data'] === 'actionModal') {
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
