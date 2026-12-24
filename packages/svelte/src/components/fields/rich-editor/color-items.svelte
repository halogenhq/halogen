<script lang="ts">
    import { colorLabel } from '@halogenhq/core/rich-editor';
    import {
        DropdownMenuGroup,
        DropdownMenuLabel,
        DropdownMenuRadioGroup,
        DropdownMenuRadioItem,
    } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { useTools } from './tools.svelte';

    const t = useTranslator();
    const tools = useTools();

    function paint(color: string) {
        const chain = tools.editor.chain().focus();
        (color ? chain.setTextColor(color) : chain.unsetTextColor()).run();
    }
</script>

<DropdownMenuGroup>
    <DropdownMenuLabel>{t('forms.fields.editor.text_color')}</DropdownMenuLabel>
    <DropdownMenuRadioGroup bind:value={() => tools.color, (color) => paint(color ?? '')}>
        <DropdownMenuRadioItem value="" closeOnSelect>
            <span aria-hidden="true" class="size-3 rounded-full border border-border bg-foreground"></span>
            {t('forms.fields.editor.remove_color')}
        </DropdownMenuRadioItem>
        {#each tools.colors as option (option.name)}
            <DropdownMenuRadioItem value={option.name} closeOnSelect>
                <span
                    aria-hidden="true"
                    class="size-3 rounded-full"
                    style:background={`light-dark(${option.color}, ${option.darkColor})`}
                ></span>
                {colorLabel(option, t)}
            </DropdownMenuRadioItem>
        {/each}
    </DropdownMenuRadioGroup>
</DropdownMenuGroup>
