<script lang="ts">
    import type { DiscussionMailState } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { sectionId } from '@/components/fields/section.svelte';
    import { Section } from '@/components/patterns/section';
    import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
    import { Switch } from '@/components/ui/switch';
    import { useTranslator } from '@/lib/i18n';

    // The switch saves at once, apart from the profile's form.
    let { state: mail }: { state: DiscussionMailState } = $props();
    const t = useTranslator();
    const id = $props.id();
    const save = (enabled: boolean) =>
        router.put(
            mail.url,
            { enabled },
            {
                preserveScroll: true,
                preserveState: true,
                optimistic: () => ({ discussionMail: { ...mail, enabled } }),
            },
        );
</script>

<Section id={sectionId(t('auth.discussion_mail.title'))} aside title={t('auth.discussion_mail.title')}>
    <Field orientation="horizontal">
        <Switch {id} bind:checked={() => mail.enabled, save} aria-describedby={`${id}-description`} />
        <FieldContent>
            <FieldLabel for={id}>{t('auth.discussion_mail.label')}</FieldLabel>
            <FieldDescription id={`${id}-description`}>{t('auth.discussion_mail.description')}</FieldDescription>
        </FieldContent>
    </Field>
</Section>
