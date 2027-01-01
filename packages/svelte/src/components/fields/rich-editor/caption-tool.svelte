<script lang="ts">
    import { captionImage } from '@halogenhq/core/rich-editor';
    import { ToolbarButton } from '@ui-sdk/svelte/toolbar';
    import { toolClass } from '@/components/fields/tool-button.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useTools } from './tools.svelte';

    const t = useTranslator();
    const tools = useTools();
</script>

<ToolbarButton
    class={toolClass}
    onmousedown={(event: MouseEvent) => event.preventDefault()}
    onclick={() => captionImage(tools.editor)}
>
    {t('forms.fields.editor.caption')}
</ToolbarButton>
