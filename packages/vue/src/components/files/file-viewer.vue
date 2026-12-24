<script setup lang="ts">
import { fileKind, formatBytes, zoomBy, ZOOMS, type ShownFile } from '@halogenhq/core/files';
import {
    ChevronLeftIcon,
    ChevronRightIcon,
    DownloadIcon,
    ExternalLinkIcon,
    ScanIcon,
    ZoomInIcon,
    ZoomOutIcon,
} from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, ref } from 'vue';
import DownloadLink from '@/components/files/download-link.vue';
import FileStage from '@/components/files/file-stage.vue';
import ViewerButton from '@/components/files/viewer-button.vue';
import { Button } from '@/components/patterns/button';
import DialogContent from '@/components/patterns/dialog.vue';
import { Dialog, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { files, index } = defineProps<{ files: ShownFile[]; index: number; open: boolean }>();
const emit = defineEmits<{
    'update:index': [index: number];
    close: [];
    // After the dialog's exit.
    closed: [];
}>();
const t = useTranslator();
const locale = useFormattingLocale();
const zoom = ref(1);
const file = computed(() => files[index]);
const place = computed(() => ({ current: index + 1, total: files.length }));
const several = computed(() => files.length > 1);
const isImage = computed(() => file.value.viewer === 'image');

function walk(step: number) {
    const next = (index + step + files.length) % files.length;
    zoom.value = 1;
    announce(t('files.viewer.shown', { ...place.value, name: files[next].name, current: next + 1 }));
    emit('update:index', next);
}

function onKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
    // A player seeks with the arrows, and a zoomed image scrolls with them.
    const held = event.target instanceof HTMLMediaElement || zoom.value > 1;
    const isRightToLeft = getComputedStyle(event.currentTarget as HTMLElement).direction === 'rtl';
    const isForward = event.key === (isRightToLeft ? 'ArrowLeft' : 'ArrowRight');
    if (several.value && !held && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) walk(isForward ? 1 : -1);
    else if (isImage.value && (event.key === '+' || event.key === '=')) zoom.value = zoomBy(zoom.value, 1);
    else if (isImage.value && event.key === '-') zoom.value = zoomBy(zoom.value, -1);
    else if (isImage.value && event.key === '0') zoom.value = 1;
    else return;
    event.preventDefault();
}

const facts = computed(() =>
    [
        fileKind(file.value) ?? t('files.kind'),
        file.value.size !== undefined && formatBytes(file.value.size, locale.value),
        several.value && t('files.viewer.position', place.value),
    ]
        .filter(Boolean)
        .join(' · '),
);
</script>

<template>
    <Dialog
        :open="open"
        :container="body"
        @update:open="(next: boolean) => next || emit('close')"
        @open-change-complete="(next: boolean) => next || emit('closed')"
    >
        <!-- In the body, out of the cell or the entry that opened it, whose styles cap an image. -->
        <DialogContent
            initial-focus="content"
            :class="cn('responsive-dialog gap-3 sm:max-w-5xl', (several || file.viewer !== 'audio') && 'h-dvh')"
            @keydown="onKeydown"
        >
            <DialogHeader class="gap-1 pe-8">
                <DialogTitle class="leading-snug wrap-anywhere">{{ file.name }}</DialogTitle>
                <DialogDescription>{{ facts }}</DialogDescription>
            </DialogHeader>
            <FileStage :key="index" v-model:zoom="zoom" :file="file" />
            <div class="@container flex flex-wrap items-center gap-2">
                <div v-if="several" class="flex gap-1">
                    <ViewerButton :icon="ChevronLeftIcon" :label="t('files.viewer.previous')" flips @press="walk(-1)" />
                    <ViewerButton :icon="ChevronRightIcon" :label="t('files.viewer.next')" flips @press="walk(1)" />
                </div>
                <div v-if="isImage" class="flex gap-1">
                    <ViewerButton
                        :icon="ZoomOutIcon"
                        :label="t('files.viewer.zoom_out')"
                        :disabled="zoom === 1"
                        @press="zoom = zoomBy(zoom, -1)"
                    />
                    <ViewerButton
                        :icon="ScanIcon"
                        :label="t('files.viewer.zoom_reset')"
                        :disabled="zoom === 1"
                        @press="zoom = 1"
                    />
                    <ViewerButton
                        :icon="ZoomInIcon"
                        :label="t('files.viewer.zoom_in')"
                        :disabled="zoom === ZOOMS.at(-1)"
                        @press="zoom = zoomBy(zoom, 1)"
                    />
                </div>
                <div class="ms-auto flex gap-1">
                    <Button v-if="file.downloadUrl" variant="outline" size="sm">
                        <template #render="{ props, children }">
                            <DownloadLink :file="file" v-bind="props"><component :is="children" /></DownloadLink>
                        </template>
                        <DownloadIcon aria-hidden="true" />
                        <span class="@max-md:sr-only">{{ t('files.viewer.download') }}</span>
                    </Button>
                    <Button variant="outline" size="sm">
                        <template #render="{ props, children }">
                            <a v-bind="props" :href="file.url" target="_blank" rel="noopener noreferrer"
                                ><component :is="children"
                            /></a>
                        </template>
                        <ExternalLinkIcon aria-hidden="true" />
                        <span class="@max-md:sr-only">{{ t('files.viewer.open_tab') }}</span>
                    </Button>
                </div>
            </div>
        </DialogContent>
    </Dialog>
</template>
