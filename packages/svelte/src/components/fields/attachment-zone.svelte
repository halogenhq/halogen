<script module lang="ts">
    // File Input holds no file of its own: each goes to the upload as it comes.
    const NO_FILES: File[] = [];
</script>

<script lang="ts">
    import {
        FileInput,
        FileInputDropzone,
        type FileInputController,
        type FileInputValueChangeDetails,
    } from '@ui-sdk/svelte/file-input';
    import type { Snippet } from 'svelte';

    // The editor in it attaches the files that the user picks, pastes into its text or drops on it. File Input leaves a
    // paste of text alone, even with a picture beside it, as a spreadsheet copies its cells.
    let {
        id,
        types,
        disabled,
        controller,
        onFiles,
        onRefuse,
        children,
    }: {
        // The editor's text, which takes what the user pastes into it.
        id: string;
        // The types that the field takes, by default any image.
        types?: string[];
        // An editor that attaches nothing still stops a dropped file, which the browser would open in place of the form.
        disabled: boolean;
        // Opens the picker.
        controller: FileInputController;
        onFiles: (files: File[], dropped?: DragEvent) => void;
        // With a file of another type, or without one as the user adds files that the field takes.
        onRefuse: (file?: File) => void;
        children: Snippet;
    } = $props();

    function take(_: File[], details: FileInputValueChangeDetails) {
        if (details.rejected.length === 0) onRefuse();
        onFiles(details.added, details.reason === 'drop' ? details.event : undefined);
    }
</script>

<FileInput
    {controller}
    bind:value={() => NO_FILES, () => {}}
    multiple
    {disabled}
    accept={types?.join(',') || 'image/*'}
    announcement={() => null}
    class="relative"
    onValueChange={take}
    onReject={(rejected) => onRefuse(rejected[0]?.file)}
>
    <FileInputDropzone pasteTarget={() => document.getElementById(id)} class="group/attachments">
        {@render children()}
    </FileInputDropzone>
</FileInput>
