<script module lang="ts">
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

<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import FlipHorizontal2Icon from '@lucide/svelte/icons/flip-horizontal-2';
    import FlipVertical2Icon from '@lucide/svelte/icons/flip-vertical-2';
    import RotateCwIcon from '@lucide/svelte/icons/rotate-cw';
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
    } from '@ui-sdk/svelte/image-cropper';
    import { onMount, untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import DialogContent from '@/components/patterns/dialog.svelte';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // On UI SDK's image cropper. The crop is never smaller than the field's `imageDimensions` allow. Closing the dialog
    // skips the image, which then doesn't upload.
    let {
        file,
        component,
        onDone,
    }: {
        file: File;
        component: FileUpload;
        // `null` when the user skips the image.
        onDone: (crop: ImageCrop | null) => void;
    } = $props();
    const t = useTranslator();
    let src = $state<string>();
    const ratios = $derived(component.imageEditorAspectRatios ?? []);
    let ratio = $state.raw<AspectRatio | undefined>(
        untrack(() => ratios[0] ?? component.imageAspectRatio ?? (component.circleCropper ? SQUARE : undefined)),
    );
    let crop = $state.raw<ImageCrop>();
    const place = $derived(crop && { width: crop.width, height: crop.height, x: crop.x, y: crop.y });
    const frame = $derived(!!component.circleCropper);

    onMount(() => {
        const url = URL.createObjectURL(file);
        src = url;
        return () => URL.revokeObjectURL(url);
    });
</script>

<Dialog bind:open={() => true, (open) => open || onDone(null)} container={body}>
    <DialogContent class="responsive-dialog sm:max-w-2xl">
        <DialogHeader class="pe-8">
            <DialogTitle>{t('forms.fields.file_upload.editor.title', { label: file.name })}</DialogTitle>
            <DialogDescription>
                {t(
                    frame
                        ? 'forms.fields.file_upload.editor.description_frame'
                        : 'forms.fields.file_upload.editor.description',
                )}
            </DialogDescription>
        </DialogHeader>
        {#if ratios.length > 1}
            <Segmented
                aria-label={t('forms.fields.file_upload.editor.ratios')}
                size="sm"
                bind:value={
                    () => (ratio ? keyOf(ratio) : ''),
                    (next) => (ratio = ratios.find((candidate) => keyOf(candidate) === next))
                }
            >
                {#each ratios as candidate (keyOf(candidate))}
                    <Segment value={keyOf(candidate)} class="h-7">{keyOf(candidate)}</Segment>
                {/each}
            </Segmented>
        {/if}
        {#if src}
            <ImageCropper
                bind:crop
                aria-label={t('forms.fields.file_upload.editor.image')}
                {src}
                mode={frame ? 'frame' : 'box'}
                shape={frame ? 'circle' : 'rectangle'}
                aspectRatio={ratio ? ratio.width / ratio.height : undefined}
                minWidth={component.imageDimensions?.minWidth ?? undefined}
                minHeight={component.imageDimensions?.minHeight ?? undefined}
                maxZoom={4}
                class="flex flex-col gap-3"
            >
                {#snippet children(state)}
                    <ImageCropperViewport
                        class={cn(
                            'mx-auto max-h-[55dvh] w-full touch-none overflow-hidden rounded-md bg-muted',
                            frame
                                ? 'aspect-square max-w-sm'
                                : 'aspect-(--image-cropper-aspect-ratio) p-3 pointer-coarse:p-4',
                        )}
                    >
                        <ImageCropperImage alt="" class="select-none" />
                        <ImageCropperSelection
                            aria-label={t('forms.fields.file_upload.editor.selection')}
                            aria-roledescription={t('forms.fields.file_upload.editor.selection_role')}
                            aria-valuetext={place && t('forms.fields.file_upload.editor.selection_value', place)}
                            class="shadow-[0_0_0_9999px_rgb(0_0_0/0.5)] outline-2 outline-background focus-visible:outline-ring data-[shape=circle]:rounded-full"
                        />
                        {#if !frame}
                            {#each HANDLES as [position, label] (position)}
                                <ImageCropperHandle
                                    {position}
                                    aria-label={t(label)}
                                    aria-roledescription={t('forms.fields.file_upload.editor.handle_role')}
                                    aria-valuetext={place && t('forms.fields.file_upload.editor.handle_value', place)}
                                    class="size-4 -translate-1/2 rounded-full border-2 border-background bg-primary outline-none focus-visible:ring-3 focus-visible:ring-ring/50 pointer-coarse:size-6"
                                />
                            {/each}
                        {/if}
                    </ImageCropperViewport>
                    {#if state.error}
                        <p role="alert" class="text-sm text-destructive">
                            {t('forms.fields.file_upload.editor.failed')}
                        </p>
                    {:else if state.loading}
                        <p role="status" class="text-sm text-muted-foreground">
                            {t('forms.fields.file_upload.editor.loading')}
                        </p>
                    {/if}
                    <div class="flex flex-wrap items-center gap-2">
                        {#if frame}
                            <ImageCropperZoom
                                aria-label={t('forms.fields.file_upload.editor.zoom')}
                                class="me-auto w-40 accent-primary"
                            />
                        {/if}
                        <ImageCropperRotate>
                            {#snippet render({ props })}
                                <Button {...props} type="button" variant="outline" size="sm">
                                    <RotateCwIcon aria-hidden="true" />
                                    {t('forms.fields.file_upload.editor.rotate')}
                                </Button>
                            {/snippet}
                        </ImageCropperRotate>
                        <ImageCropperFlip>
                            {#snippet render({ props })}
                                <Button {...props} type="button" variant="outline" size="sm">
                                    <FlipHorizontal2Icon aria-hidden="true" />
                                    {t('forms.fields.file_upload.editor.flip')}
                                </Button>
                            {/snippet}
                        </ImageCropperFlip>
                        <ImageCropperFlip direction="vertical">
                            {#snippet render({ props })}
                                <Button {...props} type="button" variant="outline" size="sm">
                                    <FlipVertical2Icon aria-hidden="true" />
                                    {t('forms.fields.file_upload.editor.flip_vertical')}
                                </Button>
                            {/snippet}
                        </ImageCropperFlip>
                    </div>
                {/snippet}
            </ImageCropper>
        {/if}
        <DialogFooter>
            <Button type="button" variant="outline" onclick={() => onDone(null)}>
                {t('forms.fields.file_upload.editor.cancel')}
            </Button>
            <Button type="button" disabled={!crop} onclick={() => crop && onDone(crop)}>
                {t('forms.fields.file_upload.editor.save')}
            </Button>
        </DialogFooter>
    </DialogContent>
</Dialog>
