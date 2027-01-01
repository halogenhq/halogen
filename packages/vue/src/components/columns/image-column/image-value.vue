<script lang="ts">
import { imageAlt, imagesOf, type ShownFile, type ShownImage, openLabel } from '@halogenhq/core/files';
import type { ImageFormat } from '@halogenhq/core/value-look';

// In pixels.
const OVERLAP = 8;
const RING = 2;

// An entry's images or colors stay on one line unless the entry wraps them, or its place is a phone's. The entry is the
// container: one here would have no width beside a button, where the value's own width counts.
export const NARROW_VALUES = 'min-w-0 @max-md:[&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full';

export const OPENS_IMAGE =
    'block cursor-zoom-in outline-none focus-visible:relative focus-visible:ring-2 focus-visible:ring-ring';
</script>

<script setup lang="ts">
import { computed } from 'vue';
import Captioned from './captioned.vue';
import IconBox from './icon-box.vue';
import { Placeholder } from '@/components/columns/placeholder';
import { useFileViewer } from '@/components/files/use-file-viewer';
import { useTranslator } from '@/lib/i18n';
import { FileIcon } from '@lucide/vue';
import { cn } from '@/lib/cn';

const { format, value, size, captions, placeholder } = defineProps<{
    format: ImageFormat;
    value: unknown;
    size: number;
    captions?: boolean;
    placeholder?: string | null;
}>();

const t = useTranslator();

const sources = computed<ShownImage[]>(() => {
    const images = imagesOf(value);
    return images.length || !format.defaultUrl ? images : [{ url: format.defaultUrl }];
});
// The images of a stack cover each other, so it has no room for captions.
const hasCaptions = computed(() => captions && !format.stacked && sources.value.some(({ caption }) => caption));
const files = computed(() => sources.value.flatMap(({ file }) => file ?? []));
const { opener, viewer: Viewer } = useFileViewer(files);
const shown = computed(() => (format.limit ? sources.value.slice(0, format.limit) : sources.value));
const more = computed(() => sources.value.length - shown.value.length);
const rounded = computed(() => (format.circular ? 'rounded-full' : 'rounded-sm'));
// The images of a stack cover each other, so the stack is one button that opens at its first.
const opensStack = computed(() => !!format.stacked && files.value.length > 0);
const opensAlone = (file?: ShownFile): file is ShownFile => !!file && !format.stacked;

const px = (length: number | string) => (typeof length === 'number' ? `${length}px` : length);
const styleOf = (index: number, hasPicture = true) => {
    const height = format.size ?? size;
    const isCropped = format.circular || format.square || format.stacked || !hasPicture;
    return {
        height: px(height),
        width: px(format.imageWidth ?? (isCropped ? height : 'auto')),
        ...(format.stacked && {
            marginInlineStart: px(index ? -(format.overlap ?? OVERLAP) : 0),
            boxShadow: `0 0 0 ${format.ring ?? RING}px var(--color-background)`,
        }),
    };
};
</script>

<template>
    <Placeholder v-if="!sources.length" :text="placeholder" />
    <span
        v-else
        data-cell-values=""
        :class="
            cn(
                'inline-flex align-middle',
                hasCaptions ? 'items-start gap-3' : 'items-center',
                format.wrap && 'flex-wrap',
                !format.stacked && !hasCaptions && 'gap-1',
            )
        "
    >
        <button
            v-if="opensStack"
            type="button"
            :aria-label="openLabel(t, imageAlt(format) || files[0].name, 0, files.length)"
            :class="cn(OPENS_IMAGE, 'inline-flex items-center', format.wrap && 'flex-wrap', rounded)"
            v-bind="opener(0)"
        >
            <img
                v-for="({ url }, index) in shown"
                :key="index"
                :src="url"
                alt=""
                loading="lazy"
                :style="styleOf(index)"
                :class="cn('max-w-none object-cover', rounded)"
            />
        </button>
        <template v-else>
            <Captioned
                v-for="({ url, name, caption, file }, index) in shown"
                :key="index"
                :caption="hasCaptions ? caption : undefined"
            >
                <IconBox
                    v-if="!url"
                    :icon="FileIcon"
                    :text="imageAlt(format, name)"
                    :circular="format.circular"
                    :style="styleOf(index, false)"
                />
                <button
                    v-else-if="opensAlone(file)"
                    type="button"
                    :aria-label="openLabel(t, imageAlt(format) || file.name, files.indexOf(file), files.length)"
                    :class="cn(OPENS_IMAGE, 'shrink-0', rounded)"
                    v-bind="opener(files.indexOf(file))"
                >
                    <img
                        :src="url"
                        alt=""
                        loading="lazy"
                        :style="styleOf(index)"
                        :class="cn('max-w-none object-cover', rounded)"
                    />
                </button>
                <img
                    v-else
                    :src="url"
                    :alt="imageAlt(format, name)"
                    loading="lazy"
                    :style="styleOf(index)"
                    :class="cn('max-w-none object-cover', rounded)"
                />
            </Captioned>
        </template>
        <span v-if="more > 0" :class="cn('text-xs text-muted-foreground', format.stacked && 'ps-3')">
            {{ t('table.list.more', { count: more }) }}
        </span>
        <Viewer />
    </span>
</template>
