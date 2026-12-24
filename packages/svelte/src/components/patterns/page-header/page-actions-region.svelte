<script lang="ts">
    import { useDock } from './context.svelte';

    // The end of the page's main region, which takes the bar of its actions.
    const dock = useDock();

    function hold(region: HTMLElement) {
        if (!dock) return;
        dock.region = region;
        return () => void (dock.region = null);
    }
</script>

<div {@attach hold} class="contents"></div>
