<script lang="ts">
    import type { FileDetails } from '@halogenhq/core';
    import { expiresSoon } from '@halogenhq/core/files';
    import { tick } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { useFileRefresh } from './file-refresh';

    // Downloads `file`, after a refresh of the page's files when its link has expired.
    let { file, children, ...props }: SvelteHTMLElements['a'] & { file: FileDetails } = $props();
    const refresh = useFileRefresh();
    // The click that follows a refresh goes through, whatever the browser's clock says of the link.
    let passes = false;

    async function follow(event: MouseEvent) {
        if (passes || !refresh.current || !expiresSoon(file)) return;
        event.preventDefault();
        const link = event.currentTarget as HTMLAnchorElement;
        await refresh.current();
        await tick();
        passes = true;
        link.click();
        passes = false;
    }
</script>

<a {...props} href={file.downloadUrl} download={file.name} onclick={follow}>{@render children?.()}</a>
