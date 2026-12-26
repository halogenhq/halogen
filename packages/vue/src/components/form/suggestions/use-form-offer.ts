import { recordKey, type FormStore, type Resource, type ResourceRecord } from '@halogenhq/core';
import { offerContext, sharedFormValues, sharedPlace } from '@halogenhq/core/assistant-context';
import { computed, watchPostEffect } from 'vue';
import { useTranslator } from '@/lib/i18n';

// The form offers its values to a message, and takes the assistant's suggestions for its record while it shows. A locked
// record's form saves nothing, so it offers nothing, and neither does one of a resource that isn't open to the assistant.
export function useFormOffer(store: FormStore, resource: () => Resource, record: () => ResourceRecord | undefined) {
    const t = useTranslator();
    const label = computed(() => t('assistant.context.form'));
    const slug = computed(() => resource().slug);
    const openToAi = computed(() => resource().openToAi);
    const isLocked = computed(() => !!resource().form.locked);
    const key = computed(() => {
        const edited = record();
        return edited ? recordKey(resource(), edited) : undefined;
    });
    watchPostEffect((onCleanup) => {
        const place = sharedPlace({ slug: slug.value, openToAi: openToAi.value });
        if (isLocked.value || !place) return;
        const about = { type: 'form' as const, ...place };
        const edited = key.value;
        onCleanup(
            offerContext({
                type: about.type,
                resource: about.resource,
                key: edited,
                label: label.value,
                read: () => {
                    const { fields, values } = store.getSnapshot();
                    return {
                        ...about,
                        ...(edited !== undefined && { key: edited }),
                        values: sharedFormValues(fields, values),
                    };
                },
                suggest: (suggestions) => store.suggest(suggestions),
            }),
        );
    });
}
