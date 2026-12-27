<script lang="ts">
import type { FileViewer } from '@halogenhq/core';
import { FileIcon, FileTextIcon, FilmIcon, ImageIcon, MusicIcon, type LucideIcon } from '@lucide/vue';

const ICONS: Record<FileViewer, LucideIcon> = {
    image: ImageIcon,
    pdf: FileTextIcon,
    audio: MusicIcon,
    video: FilmIcon,
};
</script>

<script setup lang="ts">
import type { FileDetails } from '@halogenhq/core';
import { fileKind, formatBytes } from '@halogenhq/core/files';
import { DownloadIcon } from '@lucide/vue';
import { computed } from 'vue';
import DownloadLink from '@/components/files/download-link.vue';
import type { FileOpeners } from '@/components/files/use-file-viewer';
import { Button } from '@/components/patterns/button';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// `open` is the viewer's opener of a file that the browser shows.
const { file, open } = defineProps<{ file: FileDetails; open?: ReturnType<FileOpeners['opener']> }>();

const t = useTranslator();
const locale = useFormattingLocale();
const facts = computed(() =>
    file.downloadUrl
        ? [fileKind(file) ?? t('files.kind'), file.size !== undefined && formatBytes(file.size, locale.value)]
        : [t('files.missing')],
);
</script>

<template>
    <Item variant="outline" size="sm">
        <template #render="{ props, children }">
            <li v-bind="props"><component :is="children" /></li>
        </template>
        <ItemMedia variant="icon">
            <component :is="file.viewer ? ICONS[file.viewer] : FileIcon" aria-hidden="true" />
        </ItemMedia>
        <ItemContent class="min-w-0">
            <ItemTitle class="max-w-full overflow-visible">
                <Button
                    v-if="open"
                    type="button"
                    variant="link"
                    :aria-label="t('files.open', { name: file.name })"
                    class="-mx-px h-auto min-w-0 shrink p-0 pointer-coarse:-my-3"
                    v-bind="open"
                >
                    <span class="truncate">{{ file.name }}</span>
                </Button>
                <span v-else class="truncate">{{ file.name }}</span>
            </ItemTitle>
            <ItemDescription>{{ facts.filter(Boolean).join(' · ') }}</ItemDescription>
        </ItemContent>
        <ItemActions v-if="file.downloadUrl">
            <Button variant="ghost" size="icon-sm" :aria-label="t('files.download', { name: file.name })">
                <template #render="{ props, children }">
                    <DownloadLink :file="file" v-bind="props"><component :is="children" /></DownloadLink>
                </template>
                <DownloadIcon aria-hidden="true" />
            </Button>
        </ItemActions>
    </Item>
</template>
