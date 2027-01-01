import type { DiscussionMailState } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useId } from 'react';
import { sectionId } from '@/components/fields/section';
import { Section } from '@/components/patterns/section';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { useTranslator } from '@/lib/i18n';

// The switch saves at once, apart from the profile's form.
export function DiscussionMail({ state }: { state: DiscussionMailState }) {
    const t = useTranslator();
    const id = useId();
    return (
        <Section id={sectionId(t('auth.discussion_mail.title'))} aside title={t('auth.discussion_mail.title')}>
            <Field orientation="horizontal">
                <Switch
                    id={id}
                    checked={state.enabled}
                    onCheckedChange={(enabled) =>
                        router.put(
                            state.url,
                            { enabled },
                            {
                                preserveScroll: true,
                                preserveState: true,
                                optimistic: () => ({ discussionMail: { ...state, enabled } }),
                            },
                        )
                    }
                    aria-describedby={`${id}-description`}
                />
                <FieldContent>
                    <FieldLabel htmlFor={id}>{t('auth.discussion_mail.label')}</FieldLabel>
                    <FieldDescription id={`${id}-description`}>
                        {t('auth.discussion_mail.description')}
                    </FieldDescription>
                </FieldContent>
            </Field>
        </Section>
    );
}
