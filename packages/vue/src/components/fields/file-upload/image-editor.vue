<script lang="ts">
import type { AspectRatio } from '@halogenhq/core';

const HANDLES = [
    ['nw', 'forms.fields.file_upload.editor.top_left'],
    ['ne', 'forms.fields.file_upload.editor.top_right'],
    ['se', 'forms.fields.file_upload.editor.bottom_right'],
    ['sw', 'forms.fields.file_upload.editor.bottom_left'],
] as const;

const SQUARE: AspectRatio = { width: 1, height: 1 };

const keyOf = (aspect: AspectRatio) => `${aspect.width}:${aspect.height}`;
</script>

<script setup lang="ts">
import type { FileUpload } from '@halogenhq/core';
import { FlipHorizontal2Icon, FlipVertical2Icon, RotateCwIcon } from '@lucide/vue';
import {
    ImageCropper,
    ImageCropperFlip,
    ImageCropperHandle,
    ImageCropperImage,
    ImageCropperRotate,
    ImageCropperSelection,
    ImageCropperViewport,
    ImageCropperZoom,
    type ImageCrop,
} from '@ui-sdk/vue/image-cropper';
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue';
import { Button } from '@/components/patterns/button';
import DialogContent from '@/components/patterns/dialog.vue';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// On UI SDK's image cropper. The crop is never smaller than the field's `imageDimensions` allow. Closing the dialog
// skips the image, which then doesn't upload.
const { file, component } = defineProps<{ file: File; component: FileUpload }>();
const emit = defineEmits<{
    // `null` when the user skips the image.
    done: [crop: ImageCrop | null];
}>();
const t = useTranslator();
const src = ref<string>();
const ratios = computed(() => component.imageEditorAspectRatios ?? []);
const ratio = ref<AspectRatio | undefined>(
    ratios.value[0] ?? component.imageAspectRatio ?? (component.circleCropper ? SQUARE : undefined),
);
const crop = shallowRef<ImageCrop>();
const place = computed(
    () => crop.value && { width: crop.value.width, height: crop.value.height, x: crop.value.x, y: crop.value.y },
);
const frame = computed(() => !!component.circleCropper);

onMounted(() => (src.value = URL.createObjectURL(file)));
onBeforeUnmount(() => src.value && URL.revokeObjectURL(src.value));
</script>

<template>
    <Dialog open :container="body" @update:open="(open: boolean) => open || emit('done', null)">
        <DialogContent class="responsive-dialog sm:max-w-2xl">
            <DialogHeader class="pe-8">
                <DialogTitle>{{ t('forms.fields.file_upload.editor.title', { label: file.name }) }}</DialogTitle>
                <DialogDescription>
                    {{
                        t(
                            frame
                                ? 'forms.fields.file_upload.editor.description_frame'
                                : 'forms.fields.file_upload.editor.description',
                        )
                    }}
                </DialogDescription>
            </DialogHeader>
            <Segmented
                v-if="ratios.length > 1"
                :aria-label="t('forms.fields.file_upload.editor.ratios')"
                size="sm"
                :value="ratio ? keyOf(ratio) : ''"
                @update:value="(next: string) => (ratio = ratios.find((candidate) => keyOf(candidate) === next))"
            >
                <Segment v-for="candidate in ratios" :key="keyOf(candidate)" :value="keyOf(candidate)" class="h-7">
                    {{ keyOf(candidate) }}
                </Segment>
            </Segmented>
            <ImageCropper
                v-if="src"
                v-slot="{ state }"
                v-model:crop="crop"
                :aria-label="t('forms.fields.file_upload.editor.image')"
                :src="src"
                :mode="frame ? 'frame' : 'box'"
                :shape="frame ? 'circle' : 'rectangle'"
                :aspect-ratio="ratio ? ratio.width / ratio.height : undefined"
                :min-width="component.imageDimensions?.minWidth ?? undefined"
                :min-height="component.imageDimensions?.minHeight ?? undefined"
                :max-zoom="4"
                class="flex flex-col gap-3"
            >
                <ImageCropperViewport
                    :class="
                        cn(
                            'mx-auto max-h-[55dvh] w-full touch-none overflow-hidden rounded-md bg-muted',
                            frame
                                ? 'aspect-square max-w-sm'
                                : 'aspect-(--image-cropper-aspect-ratio) p-3 pointer-coarse:p-4',
                        )
                    "
                >
                    <ImageCropperImage alt="" class="select-none" />
                    <ImageCropperSelection
                        :aria-label="t('forms.fields.file_upload.editor.selection')"
                        :aria-roledescription="t('forms.fields.file_upload.editor.selection_role')"
                        :aria-valuetext="place && t('forms.fields.file_upload.editor.selection_value', place)"
                        class="shadow-[0_0_0_9999px_rgb(0_0_0/0.5)] outline-2 outline-background focus-visible:outline-ring data-[shape=circle]:rounded-full"
                    />
                    <template v-if="!frame">
                        <ImageCropperHandle
                            v-for="[position, label] in HANDLES"
                            :key="position"
                            :position="position"
                            :aria-label="t(label)"
                            :aria-roledescription="t('forms.fields.file_upload.editor.handle_role')"
                            :aria-valuetext="place && t('forms.fields.file_upload.editor.handle_value', place)"
                            class="size-4 -translate-1/2 rounded-full border-2 border-background bg-primary outline-none focus-visible:ring-3 focus-visible:ring-ring/50 pointer-coarse:size-6"
                        />
                    </template>
                </ImageCropperViewport>
                <p v-if="state.error" role="alert" class="text-sm text-destructive">
                    {{ t('forms.fields.file_upload.editor.failed') }}
                </p>
                <p v-else-if="state.loading" role="status" class="text-sm text-muted-foreground">
                    {{ t('forms.fields.file_upload.editor.loading') }}
                </p>
                <div class="flex flex-wrap items-center gap-2">
                    <ImageCropperZoom
                        v-if="frame"
                        :aria-label="t('forms.fields.file_upload.editor.zoom')"
                        class="me-auto w-40 accent-primary"
                    />
                    <ImageCropperRotate>
                        <template #render="{ props, children }">
                            <Button v-bind="props" type="button" variant="outline" size="sm">
                                <component :is="children" />
                            </Button>
                        </template>
                        <RotateCwIcon aria-hidden="true" />
                        {{ t('forms.fields.file_upload.editor.rotate') }}
                    </ImageCropperRotate>
                    <ImageCropperFlip>
                        <template #render="{ props, children }">
                            <Button v-bind="props" type="button" variant="outline" size="sm">
                                <component :is="children" />
                            </Button>
                        </template>
                        <FlipHorizontal2Icon aria-hidden="true" />
                        {{ t('forms.fields.file_upload.editor.flip') }}
                    </ImageCropperFlip>
                    <ImageCropperFlip direction="vertical">
                        <template #render="{ props, children }">
                            <Button v-bind="props" type="button" variant="outline" size="sm">
                                <component :is="children" />
                            </Button>
                        </template>
                        <FlipVertical2Icon aria-hidden="true" />
                        {{ t('forms.fields.file_upload.editor.flip_vertical') }}
                    </ImageCropperFlip>
                </div>
            </ImageCropper>
            <DialogFooter>
                <Button type="button" variant="outline" @click="emit('done', null)">
                    {{ t('forms.fields.file_upload.editor.cancel') }}
                </Button>
                <Button type="button" :disabled="!crop" @click="crop && emit('done', crop)">
                    {{ t('forms.fields.file_upload.editor.save') }}
                </Button>
            </DialogFooter>
        </DialogContent>
    </Dialog>
</template>
