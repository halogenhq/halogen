<script lang="ts">
    import type { RevealedValue } from '@halogenhq/core';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Button } from '@/components/patterns/button';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    // What a dialog shows of values that the server never shows again, each with a button that copies it.
    let {
        title,
        description,
        values,
        onDone,
    }: { title: string; description: string; values: RevealedValue[]; onDone: () => void } = $props();
    const t = useTranslator();
    const id = $props.id();
</script>

<DialogHeader>
    <DialogTitle>{title}</DialogTitle>
    <DialogDescription>{description}</DialogDescription>
</DialogHeader>
<FieldGroup>
    {#each values as { label, value }, index (index)}
        <Field>
            <FieldLabel for={`${id}-${index}`}>{label}</FieldLabel>
            <div class="flex gap-2">
                <Input id={`${id}-${index}`} {value} readonly class="font-mono" />
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={t('table.copy', { label })}
                    onclick={() => void copyText(value, t)}
                >
                    <CopyIcon aria-hidden="true" />
                </Button>
            </div>
        </Field>
    {/each}
</FieldGroup>
<DialogFooter><Button onclick={() => onDone()}>{t('ai.tokens.done')}</Button></DialogFooter>
