<script lang="ts">
    import { followFiles } from '@halogenhq/core';
    import type { ShownFile } from '@halogenhq/core/files';
    import { onMount } from 'svelte';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';

    // The layout's viewer of the file that an action's run answers with, which outlives the modal that ran it.
    let files = $state.raw<ShownFile[]>([]);
    const viewer = useFileViewer(() => files);
    onMount(() =>
        followFiles((file) => {
            files = [file];
            viewer.opener(0).onclick();
        }),
    );
</script>

<OpenedFile {viewer} />
