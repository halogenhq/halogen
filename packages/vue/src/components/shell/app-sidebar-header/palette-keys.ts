import type { Panel } from '@halogenhq/core';

// Each apart by a space, as UI SDK takes them: the global search's key bindings, or ⌘K or Ctrl+K in a panel without
// one.
export function paletteKeys(panel: Pick<Panel, 'globalSearch'>): string {
    return panel.globalSearch?.keyBindings || 'mod+k';
}
