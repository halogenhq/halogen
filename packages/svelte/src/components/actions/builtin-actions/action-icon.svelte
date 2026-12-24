<script module lang="ts">
    import type { BuiltinActionName, IconAlias } from '@halogenhq/core';
    import type { LucideIcon } from '@lucide/svelte';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import EyeIcon from '@lucide/svelte/icons/eye';
    import LinkIcon from '@lucide/svelte/icons/link';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import RotateCcwIcon from '@lucide/svelte/icons/rotate-ccw';
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import UnlinkIcon from '@lucide/svelte/icons/unlink';
    import UploadIcon from '@lucide/svelte/icons/upload';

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
</script>

<script lang="ts">
    import { builtinName, hasOwnIcon, type Action } from '@halogenhq/core';
    import type { LucideProps } from '@lucide/svelte';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import Icon from '@/components/icon.svelte';

    // A built-in's icon stands for its label or marks a menu's item, as Filament's table and grouped icons do: beside a
    // label that the trigger shows, it repeats what the label says. An icon that the host sets shows as its own
    // actions' do.
    let { action, labelled = false, ...props }: LucideProps & { action: Action; labelled?: boolean } = $props();
    const builtin = $derived.by(() => {
        const name = builtinName(action);
        return name && !hasOwnIcon(action) ? ICONS[name] : undefined;
    });
</script>

{#if builtin}
    {#if !labelled}<AliasedIcon {...props} alias={builtin[0]} fallback={builtin[1]} />{/if}
{:else if action.icon}
    <Icon {...props} name={action.icon} />
{/if}
