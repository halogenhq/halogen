<script setup lang="ts">
import type { SavedView, SavedViewWrite, SavedViews, TableLayout } from '@halogenhq/core';
import {
    savedViewsUrl,
    viewGroups,
    viewQuery,
    viewUrl,
    writeSavedView,
    type SavedViewNaming,
    type shownView,
} from '@halogenhq/core/table';
import { BookmarkIcon, ChevronDownIcon } from '@lucide/vue';
import { computed, ref, shallowRef, type HTMLAttributes } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import { Button, type ButtonVariant } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsVisiting } from '@/lib/writes';
import NameDialog from './name-dialog.vue';

// A change waits for a write or a visit in flight, which it would interrupt.
const {
    views,
    shown,
    url,
    base,
    layout,
    variant = 'outline',
    class: className,
} = defineProps<{
    views: SavedViews;
    // The view that the list is in.
    shown: ReturnType<typeof shownView>;
    // The page's URL, whose query a view keeps.
    url: string;
    // The list's address, without its query.
    base: string;
    layout: TableLayout;
    variant?: ButtonVariant;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ apply: [url: string]; layout: [layout: TableLayout] }>();
const t = useTranslator();
const visiting = useIsVisiting();
const naming = shallowRef<SavedViewNaming>();
const deleting = shallowRef<SavedView>();
const isDeleting = ref(false);
const selected = computed(() => shown?.view);
// The layout of a view that opens comes before its records.
const isEdited = computed(() => shown?.isEdited === true && !visiting.value);
const groups = computed(() => {
    const { mine, shared } = viewGroups(views.views);
    return [
        { name: 'mine', label: t('table.views.mine'), views: mine },
        { name: 'shared', label: t('table.views.shared'), views: shared },
    ].filter((group) => group.views.length > 0);
});
const triggerLabel = computed(
    () =>
        selected.value &&
        [t('table.views.trigger', { name: selected.value.name }), isEdited.value && t('table.views.edited')]
            .filter(Boolean)
            .join(', '),
);

function apply(id: string | null) {
    const view = views.views.find((candidate) => candidate.id === id);
    if (!view) return;
    emit('apply', viewUrl(base, view.state.query));
    if (view.state.layout) emit('layout', view.state.layout);
}
const change = (view: SavedView, body: SavedViewWrite) => writeSavedView('patch', savedViewsUrl(base, view.id), body);
function submit(named: SavedViewNaming, body: SavedViewWrite) {
    if (named.kind === 'rename') return change(named.view, { name: body.name });
    const state =
        named.kind === 'copy'
            ? { query: named.view.state.query, layout: named.view.state.layout }
            : { query: viewQuery(url), layout };
    return writeSavedView('post', savedViewsUrl(base), { ...body, ...state });
}
function askDelete(view: SavedView) {
    deleting.value = view;
    isDeleting.value = true;
}
</script>

<template>
    <DropdownMenu>
        <DropdownMenuTrigger :aria-label="triggerLabel">
            <template #render="{ props, children }">
                <Button :variant="variant" v-bind="props" :class="cn('min-w-0', className)">
                    <component :is="children" />
                </Button>
            </template>
            <BookmarkIcon aria-hidden="true" :class="cn(selected && 'fill-current')" />
            <span class="max-w-40 truncate">{{ selected?.name ?? t('table.views.label') }}</span>
            <span v-if="isEdited" class="text-xs font-normal text-muted-foreground">{{ t('table.views.edited') }}</span>
            <ChevronDownIcon aria-hidden="true" class="ms-auto text-muted-foreground" />
        </DropdownMenuTrigger>
        <DropdownMenuContent :align="variant === 'ghost' ? 'end' : 'start'" class="w-72">
            <EmptyState v-if="groups.length === 0" size="compact" title-as="p" :title="t('table.views.empty')" />
            <DropdownMenuGroup v-for="group in groups" :key="group.name">
                <DropdownMenuLabel>{{ group.label }}</DropdownMenuLabel>
                <DropdownMenuRadioGroup
                    :name="group.name"
                    :value="(!shown?.isEdited && selected?.id) || ''"
                    @update:value="apply"
                >
                    <DropdownMenuRadioItem v-for="view in group.views" :key="view.id" :value="view.id" close-on-select>
                        <span class="min-w-0 truncate text-start">{{ view.name }}</span>
                        <span
                            v-if="view.isOwn && (view.isDefault || view.shared)"
                            class="ms-auto shrink-0 text-xs text-muted-foreground"
                            >{{ t(view.isDefault ? 'table.views.default' : 'table.views.shared_badge') }}</span
                        >
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem :disabled="visiting" @select="naming = { kind: 'save' }">
                {{ t('table.views.save') }}
            </DropdownMenuItem>
            <template v-if="selected?.isOwn">
                <DropdownMenuItem :disabled="visiting" @select="change(selected, { query: viewQuery(url), layout })">
                    <span class="truncate">{{ t('table.views.update', { name: selected.name }) }}</span>
                </DropdownMenuItem>
                <DropdownMenuItem :disabled="visiting" @select="naming = { kind: 'rename', view: selected }">
                    {{ t('table.views.rename') }}
                </DropdownMenuItem>
                <DropdownMenuItem :disabled="visiting" @select="change(selected, { isDefault: !selected.isDefault })">
                    {{ t(selected.isDefault ? 'table.views.remove_default' : 'table.views.make_default') }}
                </DropdownMenuItem>
                <DropdownMenuItem
                    v-if="views.canShare || selected.shared"
                    :disabled="visiting"
                    @select="change(selected, { shared: !selected.shared })"
                >
                    {{ t(selected.shared ? 'table.views.unshare' : 'table.views.share') }}
                </DropdownMenuItem>
                <DropdownMenuItem variant="destructive" :disabled="visiting" @select="askDelete(selected)">
                    {{ t('table.views.delete') }}
                </DropdownMenuItem>
            </template>
            <DropdownMenuItem
                v-if="selected && !selected.isOwn"
                :disabled="visiting"
                @select="naming = { kind: 'copy', view: selected }"
            >
                {{ t('table.views.copy') }}
            </DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
    <NameDialog
        v-if="naming"
        :key="naming.kind === 'save' ? 'save' : `${naming.kind}-${naming.view.id}`"
        :naming="naming"
        :can-share="views.canShare"
        :submit="(body) => submit(naming!, body)"
        @closed="naming = undefined"
    />
    <ConfirmDialog
        v-model:open="isDeleting"
        :title="t('table.views.delete_dialog.heading', { name: deleting?.name ?? '' })"
        :description="t('table.views.delete_dialog.description')"
        :submit="t('table.views.delete_dialog.confirm')"
        danger
        @confirm="deleting && writeSavedView('delete', savedViewsUrl(base, deleting.id), {})"
    />
</template>
