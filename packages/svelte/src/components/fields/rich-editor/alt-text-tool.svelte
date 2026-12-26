<script lang="ts">
    import { ALT_TEXT_PROMPT } from '@halogenhq/core/rich-editor';
    import { ToolbarButton } from '@ui-sdk/svelte/toolbar';
    import { toolClass } from '@/components/fields/tool-button.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useTools } from './tools.svelte';

    const t = useTranslator();
    const tools = useTools();
</script>

<ToolbarButton
    aria-haspopup="dialog"
    class={toolClass}
    onmousedown={(event: MouseEvent) => event.preventDefault()}
    onclick={(event: MouseEvent) => tools.ask(ALT_TEXT_PROMPT, event.currentTarget as HTMLElement)}
>
    {t('forms.fields.editor.alt_text')}
</ToolbarButton>
