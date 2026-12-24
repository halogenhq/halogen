<script lang="ts">
    import type { WidgetsScene } from '@halogenhq/conformance/scene';
    import { Widgets } from '@/components/widgets/widget';

    let { scene }: { scene: WidgetsScene } = $props();
</script>

<Widgets widgets={scene.widgets} />
