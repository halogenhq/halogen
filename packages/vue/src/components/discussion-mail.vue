<script setup lang="ts">
import type { DiscussionMailState } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { useId } from 'vue';
import { sectionId } from '@/components/fields/section.vue';
import { Section } from '@/components/patterns/section';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { useTranslator } from '@/lib/i18n';

// The switch saves at once, apart from the profile's form.
const { state } = defineProps<{ state: DiscussionMailState }>();
const t = useTranslator();
const id = useId();
const save = (enabled: boolean) =>
    router.put(
        state.url,
        { enabled },
        {
            preserveScroll: true,
            preserveState: true,
            optimistic: () => ({ discussionMail: { ...state, enabled } }),
        },
    );
</script>

<template>
    <Section :id="sectionId(t('auth.discussion_mail.title'))" aside :title="t('auth.discussion_mail.title')">
        <Field orientation="horizontal">
            <Switch :id="id" :checked="state.enabled" :aria-describedby="`${id}-description`" @update:checked="save" />
            <FieldContent>
                <FieldLabel :for="id">{{ t('auth.discussion_mail.label') }}</FieldLabel>
                <FieldDescription :id="`${id}-description`">{{
                    t('auth.discussion_mail.description')
                }}</FieldDescription>
            </FieldContent>
        </Field>
    </Section>
</template>
