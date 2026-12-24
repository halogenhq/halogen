<script lang="ts">
    import type { CreatedAccessToken } from '@halogenhq/core';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Button } from '@/components/patterns/button';
    import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    // Shown once, with the panel's MCP URL that a client connects to, which a panel that serves its HTTP API alone has
    // none of.
    let { created, onDone }: { created: CreatedAccessToken; onDone: () => void } = $props();
    const t = useTranslator();
    const id = $props.id();
    const texts = $derived([
        { field: 'token', label: t('ai.tokens.token'), value: created.plainText },
        ...(created.mcpUrl === undefined ? [] : [{ field: 'mcp', label: t('ai.mcp_url'), value: created.mcpUrl }]),
    ]);
</script>

<DialogHeader>
    <DialogTitle>{t('ai.tokens.created')}</DialogTitle>
    <DialogDescription>{t('ai.tokens.copy_once')}</DialogDescription>
</DialogHeader>
<FieldGroup>
    {#each texts as { field, label, value } (field)}
        <Field>
            <FieldLabel for={`${id}-${field}`}>{label}</FieldLabel>
            <div class="flex gap-2">
                <Input id={`${id}-${field}`} {value} readonly class="font-mono" />
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={`${t('ai.copy')} ${label}`}
                    onclick={() => void copyText(value, t)}
                >
                    <CopyIcon aria-hidden="true" />
                </Button>
            </div>
        </Field>
    {/each}
</FieldGroup>
<DialogFooter><Button onclick={() => onDone()}>{t('ai.tokens.done')}</Button></DialogFooter>
