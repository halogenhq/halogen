<script setup lang="ts">
import type { SavedScreen, ScreenSource } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { EllipsisIcon, RefreshCwIcon } from '@lucide/vue';
import { computed, ref } from 'vue';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import { Button } from '@/components/patterns/button';
import RenameDialog from '@/components/rename-dialog.vue';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toastErrors } from '@/lib/writes';

// A screen's page reads it anew with **Refresh**. A screen of a conversation is saved, and another user's is copied,
// each opening the user's own. The owner of a saved one shares, pins, renames and deletes it. Each write is a visit,
// whose page brings the sidebar's pinned screens and the server's toast.
const { saved, source } = defineProps<{ saved?: SavedScreen; source?: ScreenSource }>();

const TITLE_LIMIT = 120;

const t = useTranslator();
const panel = usePanel();
const assistant = computed(() => panel.value.assistant);
const screensUrl = computed(() => assistant.value?.screensUrl);
const busy = ref(false);
const renaming = ref(false);
const deleting = ref(false);

const writing = {
    onStart: () => void (busy.value = true),
    onFinish: () => void (busy.value = false),
    onError: toastErrors,
};
const refresh = () => router.reload({ only: ['view'] });
const save = (url: string, screen: ScreenSource) => router.post(url, { source: { ...screen } }, writing);
const copy = (url: string, id: string) => router.post(url, { copy: id }, writing);
const change = (url: string, changes: { shared?: boolean; pinned?: boolean }) =>
    router.patch(url, changes, { ...writing, preserveScroll: true, preserveState: true });
const rename = (url: string, title: string) =>
    new Promise<boolean>((resolve) =>
        router.patch(
            url,
            { title },
            {
                preserveScroll: true,
                preserveState: true,
                onSuccess: () => resolve(true),
                onError: toastErrors,
                onFinish: () => resolve(false),
            },
        ),
    );
</script>

<template>
    <div class="flex items-center gap-2">
        <Button variant="outline" @click="refresh">
            <RefreshCwIcon aria-hidden="true" data-icon="inline-start" />{{ t('screens.refresh') }}
        </Button>
        <Button
            v-if="source && screensUrl"
            :disabled="busy"
            :aria-busy="busy || undefined"
            @click="() => save(screensUrl!, source!)"
        >
            {{ t('screens.save') }}
        </Button>
        <!-- The copy is the viewer's own and private. -->
        <Button
            v-if="saved && !saved.isOwn && screensUrl"
            :disabled="busy"
            :aria-busy="busy || undefined"
            @click="() => copy(screensUrl!, saved!.id)"
        >
            {{ t('screens.copy') }}
        </Button>
        <DropdownMenu v-if="saved?.isOwn && screensUrl">
            <DropdownMenuTrigger>
                <template #render="{ props, children }">
                    <Button
                        variant="outline"
                        size="icon"
                        :aria-label="t('actions.more')"
                        :disabled="busy"
                        v-bind="props"
                    >
                        <component :is="children" />
                    </Button>
                </template>
                <EllipsisIcon aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="w-auto min-w-48">
                <DropdownMenuGroup>
                    <!-- A user who may no longer share still stops sharing. -->
                    <DropdownMenuCheckboxItem
                        v-if="assistant?.canShareScreens || saved.shared"
                        :checked="saved.shared === true"
                        @checked-change="(shared: boolean) => change(saved!.url, { shared })"
                    >
                        {{ t('screens.share') }}
                    </DropdownMenuCheckboxItem>
                    <DropdownMenuCheckboxItem
                        :checked="saved.pinned === true"
                        @checked-change="(pinned: boolean) => change(saved!.url, { pinned })"
                    >
                        {{ t('screens.pin') }}
                    </DropdownMenuCheckboxItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem @click="renaming = true">{{ t('screens.rename') }}</DropdownMenuItem>
                    <DropdownMenuItem variant="destructive" @click="deleting = true">
                        {{ t('actions.delete') }}
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
        <template v-if="saved && screensUrl">
            <RenameDialog
                v-if="renaming"
                :title="saved.title"
                :limit="TITLE_LIMIT"
                :rename="(title) => rename(saved!.url, title)"
                @close="renaming = false"
            />
            <ConfirmDialog
                v-model:open="deleting"
                :title="t('screens.delete.heading', { title: saved.title })"
                :description="t(saved.shared ? 'screens.delete.shared' : 'screens.delete.description')"
                :submit="t('actions.delete')"
                danger
                @confirm="router.delete(saved.url, writing)"
            />
        </template>
    </div>
</template>
