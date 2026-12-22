import {
    builtinLabel,
    builtinName,
    hasOwnIcon,
    type Action,
    type BuiltinActionName,
    type IconAlias,
    type MessageKey,
    type Translator,
} from '@halogenhq/core';
import {
    DownloadIcon,
    EyeIcon,
    LinkIcon,
    PencilIcon,
    PlusIcon,
    RotateCcwIcon,
    Trash2Icon,
    UnlinkIcon,
    UploadIcon,
    type LucideIcon,
} from 'lucide-react';
import { AliasedIcon, Icon } from '@/components/icon';

// On the selected records.
const BULK_LABELS: Partial<Record<BuiltinActionName, MessageKey>> = {
    delete: 'table.selection.delete',
    restore: 'table.selection.restore',
    'force-delete': 'table.selection.force_delete',
};

// Bundled rather than loaded as icon chunks, with the place whose icon the panel's `icons` replaces.
const ICONS: Record<BuiltinActionName, [IconAlias, LucideIcon]> = {
    edit: ['editAction', PencilIcon],
    view: ['viewAction', EyeIcon],
    delete: ['deleteAction', Trash2Icon],
    create: ['createAction', PlusIcon],
    attach: ['attachAction', LinkIcon],
    detach: ['detachAction', UnlinkIcon],
    associate: ['associateAction', LinkIcon],
    dissociate: ['dissociateAction', UnlinkIcon],
    export: ['exportAction', DownloadIcon],
    import: ['importAction', UploadIcon],
    restore: ['restoreAction', RotateCcwIcon],
    'force-delete': ['forceDeleteAction', Trash2Icon],
};

// A built-in action's label is in the panel's own words, a create's with `modelLabel`, unless the host words it.
export function actionLabel(action: Action, t: Translator, bulk = false, modelLabel?: string) {
    const label = builtinLabel(action, t, modelLabel);
    if (label === undefined) return action.label;
    const key = bulk && BULK_LABELS[builtinName(action)!];
    return key ? t(key) : label;
}

// The heading of what the built-in action opens when the host words the action, or none.
export function recordHeading(action: Action, t: Translator, record?: string, modelLabel?: string) {
    if (action.modalHeading) return action.modalHeading;
    if (builtinLabel(action, t, modelLabel) !== undefined) return undefined;
    const { label } = action;
    return record === undefined ? label : t('actions.modal.heading_record', { label, record });
}

// A built-in's icon stands for its label or marks a menu's item, as Filament's table and grouped icons do: beside a
// label that the trigger shows, it repeats what the label says. An icon that the host sets shows as its own actions' do.
export function ActionIcon({
    action,
    labelled,
    className,
}: {
    action: Action;
    labelled?: boolean;
    className?: string;
}) {
    const builtin = builtinName(action);
    if (builtin && !hasOwnIcon(action)) {
        if (labelled) return null;
        const [alias, fallback] = ICONS[builtin];
        return <AliasedIcon alias={alias} fallback={fallback} className={className} />;
    }
    return action.icon ? <Icon name={action.icon} className={className} /> : null;
}
