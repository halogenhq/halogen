<script lang="ts">
    import type { EditorPrompt } from '@halogenhq/core/rich-editor';
    import type { Editor } from '@tiptap/core';
    import { createPopoverController } from '@ui-sdk/svelte/popover';
    import { Button } from '@/components/patterns/button';
    import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { Popover, PopoverContent } from '@/components/ui/popover';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';

    // The tools open one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike. It holds
    // a form, so it renders into the page's body, outside the form that holds the editor.
    let { editor }: { editor: Editor } = $props();
    const t = useTranslator();
    const id = $props.id();
    const controller = createPopoverController();
    let anchor = $state.raw<HTMLElement>();
    let prompt = $state.raw<EditorPrompt>();
    let text = $state('');
    let isRemovable = $state(false);

    // Opened from code rather than rendered open, so that the popover moves the focus to its text.
    export function open(asked: EditorPrompt, from: HTMLElement) {
        prompt = asked;
        anchor = from;
        text = asked.read(editor);
        isRemovable = !!asked.remove && text !== '';
        void controller.open({ anchor: from });
    }

    function apply(next: string) {
        prompt?.write(editor, next);
        controller.close();
    }

    function onsubmit(event: SubmitEvent) {
        event.preventDefault();
        event.stopPropagation();
        apply(text);
    }
</script>

<Popover {controller} container={body}>
    <PopoverContent
        aria-label={prompt && t(prompt.name)}
        initialFocus={() => document.getElementById(id)}
        finalFocus={anchor}
        align="start"
    >
        {#if prompt}
            <form class="flex flex-col gap-2" {onsubmit}>
                <Field>
                    <FieldLabel for={id}>{t(prompt.label)}</FieldLabel>
                    <Input
                        {id}
                        bind:value={text}
                        type={prompt.type}
                        inputmode={prompt.type}
                        placeholder={prompt.placeholder && t(prompt.placeholder)}
                        aria-describedby={prompt.help && `${id}-help`}
                        class="h-8"
                    />
                    {#if prompt.help}<FieldDescription id={`${id}-help`}>{t(prompt.help)}</FieldDescription>{/if}
                </Field>
                <div class="flex justify-end gap-2">
                    {#if isRemovable && prompt.remove}
                        <Button type="button" variant="ghost" size="sm" onclick={() => apply('')}>
                            {t(prompt.remove)}
                        </Button>
                    {/if}
                    <Button type="submit" size="sm">{t('forms.fields.editor.apply')}</Button>
                </div>
            </form>
        {/if}
    </PopoverContent>
</Popover>
