<script lang="ts">
import type { BuiltinActionName, IconAlias } from '@halogenhq/core';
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
} from '@lucide/vue';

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

<script setup lang="ts">
import { builtinName, hasOwnIcon, type Action } from '@halogenhq/core';
import { computed } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import Icon from '@/components/icon.vue';

defineOptions({ inheritAttrs: false });

// A built-in's icon stands for its label or marks a menu's item, as Filament's table and grouped icons do: beside a
// label that the trigger shows, it repeats what the label says. An icon that the host sets shows as its own actions' do.
const { action, labelled = false } = defineProps<{ action: Action; labelled?: boolean }>();
const builtin = computed(() => {
    const name = builtinName(action);
    return name && !hasOwnIcon(action) ? ICONS[name] : undefined;
});
</script>

<template>
    <template v-if="builtin">
        <AliasedIcon v-if="!labelled" v-bind="$attrs" :alias="builtin[0]" :fallback="builtin[1]" />
    </template>
    <Icon v-else-if="action.icon" v-bind="$attrs" :name="action.icon" />
</template>
