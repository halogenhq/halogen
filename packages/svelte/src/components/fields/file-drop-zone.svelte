<script module lang="ts">
    // MIME types, and extensions with their dot.
    export function accepted(types: string[], image: boolean) {
        if (types.length === 0) return image ? 'image/*' : undefined;
        return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
    }

    // File Input holds no file of its own: the field keeps tokens, so each accepted file goes to `onFiles` at once.
    const NO_FILES: File[] = [];
</script>

<script lang="ts">
    import UploadIcon from '@lucide/svelte/icons/upload';
    import {
        FileInput,
        FileInputDropzone,
        type FileInputValueChangeDetails,
        type FileRejection,
    } from '@ui-sdk/svelte/file-input';
    import type { Snippet } from 'svelte';
    import { Empty, EmptyDescription, EmptyHeader, EmptyMedia } from '@/components/ui/empty';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import FileTrigger from './file-trigger.svelte';

    // File Input checks the files' types and count, and announces what it took. It uploads nothing itself, so any field
    // that takes files can use the zone.
    let {
        id,
        label,
        multiple,
        accept,
        room,
        replacing = false,
        row = false,
        invalid,
        ariaDescribedBy,
        pastes = true,
        class: className,
        onFiles,
        onBlur,
        children: hints,
    }: {
        // The browse button's, which the field's label names, so a press on the label opens the picker.
        id: string;
        // The field's, which the button's name starts with before the word that it shows.
        label: string;
        multiple: boolean;
        // The types that the field takes (see `accepted`).
        accept?: string;
        // How many more files the field takes: File Input takes the first ones and refuses the rest.
        room: number;
        // A smaller zone says so with its own button.
        replacing?: boolean;
        // Draws the zone as one low row, beside an avatar.
        row?: boolean;
        invalid?: boolean;
        ariaDescribedBy?: string;
        // A file pasted while the focus is in the zone counts as dropped.
        pastes?: boolean;
        class?: string;
        // The files that File Input accepted.
        onFiles: (files: File[]) => void;
        onBlur?: () => void;
        // Below the call to drop, such as the largest size.
        children?: Snippet;
    } = $props();
    const t = useTranslator();
    let refused = $state.raw<FileRejection[]>([]);

    function take(_: File[], details: FileInputValueChangeDetails) {
        if (details.reason === 'paste' && !pastes) return;
        refused = [];
        onFiles(details.added);
    }
</script>

{#snippet trigger()}<FileTrigger {id} {label} {replacing} {invalid} {ariaDescribedBy} {onBlur} />{/snippet}
{#snippet hint()}{#if hints}<EmptyDescription>{@render hints()}</EmptyDescription>{/if}{/snippet}

<FileInput
    bind:value={() => NO_FILES, () => {}}
    {multiple}
    {accept}
    maxFiles={room}
    announcement={({ added }) =>
        added.length > 0 ? t('forms.fields.file_upload.added', { count: added.length }) : null}
    class={cn('flex flex-col gap-1', className)}
    onValueChange={take}
    onReject={(next) => (refused = next)}
>
    <FileInputDropzone
        class={cn(
            'gap-2 border border-input data-dragging:bg-muted data-drag-reject:border-destructive',
            replacing && 'flex-row flex-wrap justify-start p-2 text-start',
            row && 'min-h-18 flex-row flex-wrap justify-center gap-x-3 gap-y-1 px-3 py-2',
            invalid && 'border-destructive',
        )}
    >
        {#snippet render({ props })}
            <Empty {...props}>
                {#if replacing}
                    {@render trigger()}
                    <EmptyDescription>{t('forms.fields.file_upload.drop_replace')}</EmptyDescription>
                    {@render hint()}
                {:else if row}
                    <EmptyDescription class="flex items-center gap-2">
                        <UploadIcon aria-hidden="true" class="size-4 shrink-0" />
                        <span>{t('forms.fields.file_upload.drop')} {@render trigger()}</span>
                    </EmptyDescription>
                    {@render hint()}
                {:else}
                    <EmptyHeader>
                        <EmptyMedia variant="icon"><UploadIcon aria-hidden="true" /></EmptyMedia>
                        <EmptyDescription>
                            {t(multiple ? 'forms.fields.file_upload.drop_many' : 'forms.fields.file_upload.drop')}
                            {@render trigger()}
                        </EmptyDescription>
                        {@render hint()}
                    </EmptyHeader>
                {/if}
            </Empty>
        {/snippet}
    </FileInputDropzone>
    {#if refused.length > 0}
        <ul role="alert" class="flex flex-col gap-0.5 text-sm text-destructive">
            {#each refused as { file, reasons } (`${file.name}:${file.size}:${file.lastModified}`)}
                <li>
                    {t(
                        reasons.includes('file-type')
                            ? 'forms.fields.file_upload.wrong_type'
                            : 'forms.fields.file_upload.too_many',
                        { label: file.name },
                    )}
                </li>
            {/each}
        </ul>
    {/if}
</FileInput>
