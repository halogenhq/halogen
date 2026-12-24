<script lang="ts">
    import type { RenderHookScene } from '@halogenhq/conformance/scene';
    import { RenderHook } from '@/components/render-hook';

    let { scene }: { scene: RenderHookScene } = $props();
</script>

<RenderHook hook={scene.hook} />
