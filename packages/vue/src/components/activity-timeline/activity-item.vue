<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const RestoreDialog = lazyPart(() => import('@/components/activity/restore-dialog.vue'));
</script>

<script setup lang="ts">
import {
    avatarClass,
    errorMessage,
    initials,
    previewRestore,
    restorableFields,
    type ActivityEntry,
    type ActivityRestorePreview,
} from '@halogenhq/core';
import { activityLabel, actorName } from '@halogenhq/core/activity';
import { formatDate } from '@halogenhq/core/formatted-date';
import { RotateCcwIcon } from '@lucide/vue';
import { computed, ref, shallowRef } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia } from '@/components/ui/item';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import ActivityChanges from './activity-changes.vue';

const { entry } = defineProps<{ entry: ActivityEntry }>();
const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const since = (date: string) => formatDate(date, { format: 'since', locale: locale.value, timeZone: timeZone.value });
const date = computed(() => since(entry.createdAt));
const source = computed(() => entry.restoredFrom && since(entry.restoredFrom.createdAt));
const restorable = computed(() => restorableFields(entry));
const preview = shallowRef<ActivityRestorePreview | null>(null);
const previewing = ref(false);

// A field that holds its earlier value already stays out of the preview; with none left, a toast says so.
async function restore(fields: string[]) {
    previewing.value = true;
    try {
        const answer = await previewRestore(entry, fields);
        if (answer.changes.length > 0) preview.value = answer;
        else void toast({ status: 'info', title: t('activity.restore.nothing') });
    } catch (failure) {
        void toast({ status: 'danger', title: errorMessage(failure) ?? t('activity.restore.none') });
    } finally {
        previewing.value = false;
    }
}
</script>

<template>
    <Item size="sm" class="items-start px-0">
        <template #render="{ props, children }">
            <li v-bind="props"><component :is="children" /></li>
        </template>
        <ItemMedia>
            <Avatar>
                <AvatarImage v-if="entry.actor?.avatarUrl" :src="entry.actor.avatarUrl" alt="" />
                <AvatarFallback :class="entry.actor ? avatarClass(entry.actor.name) : undefined">{{
                    entry.actor ? initials(entry.actor.name) : ''
                }}</AvatarFallback>
            </Avatar>
        </ItemMedia>
        <ItemContent class="min-w-0">
            <p class="wrap-anywhere">
                <span class="font-medium">{{ actorName(entry, t) }}</span>
                {{ ' ' }}
                <span class="text-muted-foreground">{{ activityLabel(entry, t) }}</span>
            </p>
            <ItemDescription v-if="date">
                <time data-allow-mismatch :datetime="date.machine" :title="date.full">{{ date.text }}</time>
            </ItemDescription>
            <ItemDescription v-if="source" data-allow-mismatch :title="source.full">
                {{ t('activity.restored_from', { time: source.text }) }}
            </ItemDescription>
            <!-- The entry's button restores its one change. -->
            <ActivityChanges
                :changes="entry.changes"
                class="mt-2"
                :can-restore="restorable.length > 1 && !previewing"
                @restore="(field) => restore([field])"
            />
        </ItemContent>
        <ItemActions v-if="restorable.length > 0">
            <Button variant="outline" size="sm" :disabled="previewing" @click="restore(restorable)">
                <RotateCcwIcon aria-hidden="true" data-icon="inline-start" />
                {{ t('activity.restore.label') }}
            </Button>
        </ItemActions>
        <PartSuspense v-if="preview">
            <RestoreDialog :entry="entry" :preview="preview" @close="preview = null" />
        </PartSuspense>
    </Item>
</template>
