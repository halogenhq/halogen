<script lang="ts">
    import { setLink } from '@halogenhq/core/rich-editor';
    import type { Editor } from '@tiptap/core';
    import { createPopoverController } from '@ui-sdk/svelte/popover';
    import { Button } from '@/components/patterns/button';
    import { Field, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { Popover, PopoverContent } from '@/components/ui/popover';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';

    // The link tool opens one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike. It
    // holds a form, so it renders into the page's body, outside the form that holds the editor.
    let {
        editor,
        active,
    }: {
        editor: Editor;
        // The cursor is in a link.
        active: boolean;
    } = $props();
    const t = useTranslator();
    const id = $props.id();
    const controller = createPopoverController();
    let anchor = $state.raw<HTMLElement>();
    let href = $state('');

    // Opened from code rather than rendered open, so that the popover moves the focus to its address.
    export function open(from: HTMLElement) {
        anchor = from;
        href = (editor.getAttributes('link').href as string | undefined) ?? '';
        void controller.open({ anchor: from });
    }

    function apply(next: string) {
        setLink(editor, next);
        controller.close();
    }

    function onsubmit(event: SubmitEvent) {
        event.preventDefault();
        event.stopPropagation();
        apply(href);
    }
</script>

<Popover {controller} container={body}>
    <PopoverContent
        aria-label={t('forms.fields.editor.link')}
        initialFocus={() => document.getElementById(id)}
        finalFocus={anchor}
        align="start"
    >
        <form class="flex flex-col gap-2" {onsubmit}>
            <Field>
                <FieldLabel for={id}>{t('forms.fields.editor.link_url')}</FieldLabel>
                <Input
                    {id}
                    bind:value={href}
                    type="url"
                    inputmode="url"
                    placeholder={t('forms.fields.editor.link_placeholder')}
                    class="h-8"
                />
            </Field>
            <div class="flex justify-end gap-2">
                {#if active}
                    <Button type="button" variant="ghost" size="sm" onclick={() => apply('')}>
                        {t('forms.fields.editor.unlink')}
                    </Button>
                {/if}
                <Button type="submit" size="sm">{t('forms.fields.editor.apply')}</Button>
            </div>
        </form>
    </PopoverContent>
</Popover>
