import { cleanup, render as mount } from '@testing-library/vue';
import type { VNodeChild } from 'vue';
import { afterEach } from 'vitest';
import { PANEL_CONTEXT, panelContext } from '@/lib/panel-context';

afterEach(cleanup);

// Mounts what `setup` draws in an app that provides the panel, as the panel's own does.
export function render(setup: () => () => VNodeChild) {
    return mount({ setup }, { global: { provide: { [PANEL_CONTEXT as symbol]: panelContext() } } });
}
