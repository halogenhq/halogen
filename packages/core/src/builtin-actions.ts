import type { Action, BuiltinActionName, Icon } from './contract.gen';
import type { MessageKey, Translator } from './i18n';

// Each built-in action's words in the panel's catalog, and what its label and icon are on the wire unless the host sets
// them. A server sends a label by default in English or in the panel's words.
const DEFAULTS: Record<BuiltinActionName, { key: MessageKey; label: string; icon: Icon }> = {
    edit: { key: 'actions.edit', label: 'Edit', icon: 'pencil' },
    view: { key: 'actions.view', label: 'View', icon: 'eye' },
    delete: { key: 'actions.delete', label: 'Delete', icon: 'trash' },
    create: { key: 'resources.actions.new', label: 'New', icon: 'plus' },
    attach: { key: 'actions.attach', label: 'Add existing', icon: 'link' },
    detach: { key: 'actions.detach', label: 'Remove', icon: 'link-off' },
    associate: { key: 'actions.associate', label: 'Add existing', icon: 'link' },
    dissociate: { key: 'actions.dissociate', label: 'Remove', icon: 'link-off' },
    export: { key: 'table.export', label: 'Export', icon: 'download' },
    import: { key: 'table.import', label: 'Import', icon: 'upload' },
    restore: { key: 'actions.restore', label: 'Restore', icon: 'rotate-ccw' },
    'force-delete': { key: 'actions.force_delete', label: 'Delete permanently', icon: 'trash' },
};

// Its name isn't kept from the host's own actions, so it's no `BuiltinActionName`.
const REPLICATE = { name: 'replicate', key: 'actions.replicate', label: 'Duplicate' } as const;

// `undefined` for one of the host's.
/** @internal */
export function builtinName(action: Action): BuiltinActionName | undefined {
    return Object.hasOwn(DEFAULTS, action.name) ? (action.name as BuiltinActionName) : undefined;
}

// The panel's own words for the action, a create's with `modelLabel`, or none once the host words it.
export function builtinLabel(action: Action, t: Translator, modelLabel?: string): string | undefined {
    if (action.name === REPLICATE.name) {
        const words = t(REPLICATE.key);
        return action.label === REPLICATE.label || action.label === words ? words : undefined;
    }
    const builtin = builtinName(action);
    if (!builtin || (builtin === 'create' && modelLabel === undefined)) return undefined;
    const { key, label } = DEFAULTS[builtin];
    const words = t(key, { label: modelLabel ?? '' });
    const sent = builtin === 'create' ? `${label} ${modelLabel}` : label;
    return action.label === sent || action.label === words ? words : undefined;
}

// Whether the action's icon is the host's, rather than the one that the panel's `icons` may replace.
/** @internal */
export function hasOwnIcon(action: Action): boolean {
    const builtin = builtinName(action);
    return !!action.icon && (!builtin || action.icon !== DEFAULTS[builtin].icon);
}
