<script setup lang="ts">
import { imageAlt, imagesOf, openLabel } from '@halogenhq/core/files';
import type { ImageColumn } from '@halogenhq/core/table';
import { computed, ref } from 'vue';
import { OPENS_IMAGE } from '@/components/columns/image-column';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The card's image keeps its box whether its record has one, it loads or it fails, so that the lines of every card start
// at one place, with no broken image's glyph.
const { column, value } = defineProps<{ column: ImageColumn; value: unknown }>();
const t = useTranslator();
const failed = ref<string | null>(null);
const images = computed(() => imagesOf(value));
const image = computed(() => images.value.find((shown) => shown.url));
const file = computed(() => image.value?.file);
const url = computed(() => image.value?.url ?? column.defaultUrl ?? null);
const files = computed(() => images.value.flatMap((shown) => shown.file ?? []));
const { opener, viewer: Viewer } = useFileViewer(files);
const alt = computed(() => imageAlt(column, image.value?.name));
const box = computed(() => {
    const height = column.size ?? 40;
    return { width: `${column.imageWidth ?? height}px`, height: `${height}px` };
});
</script>

<template>
    <span
        :data-column="column.name"
        :class="cn('flex shrink-0 overflow-hidden bg-muted', column.circular ? 'rounded-full' : 'rounded-md')"
        :style="box"
    >
        <button
            v-if="url && url !== failed && file"
            type="button"
            :aria-label="openLabel(t, alt || file.name, 0, files.length)"
            :class="cn(OPENS_IMAGE, 'size-full focus-visible:ring-inset')"
            v-bind="opener(0)"
        >
            <img :src="url" alt="" loading="lazy" class="size-full object-cover" @error="failed = url" />
        </button>
        <img
            v-else-if="url && url !== failed"
            :src="url"
            :alt="alt"
            loading="lazy"
            class="size-full object-cover"
            @error="failed = url"
        />
        <Viewer />
    </span>
</template>
