<script lang="ts">
    import { qrCode } from '@halogenhq/core/multi-factor-authentication';

    // On a light ground that every camera reads.
    let { text, label }: { text: string; label: string } = $props();
    const code = $derived(qrCode(text));
</script>

<svg
    role="img"
    aria-label={label}
    viewBox={`0 0 ${code.size} ${code.size}`}
    shape-rendering="crispEdges"
    class="size-48 rounded-md bg-white text-black"
>
    <path d={code.path} fill="currentColor" />
</svg>
