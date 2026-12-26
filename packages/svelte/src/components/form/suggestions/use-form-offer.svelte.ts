import { recordKey, type FormStore, type Resource, type ResourceRecord } from '@halogenhq/core';
import { offerContext, sharedFormValues, sharedPlace } from '@halogenhq/core/assistant-context';
import { useTranslator } from '@/lib/i18n';

// The form offers its values to a message, and takes the assistant's suggestions for its record while it shows. A locked
// record's form saves nothing, so it offers nothing, and neither does one of a resource that isn't open to the assistant.
export function useFormOffer(store: FormStore, resource: () => Resource, record: () => ResourceRecord | undefined) {
    const t = useTranslator();
    const label = $derived(t('assistant.context.form'));
    const slug = $derived(resource().slug);
    const openToAi = $derived(resource().openToAi);
    const isLocked = $derived(!!resource().form.locked);
    const key = $derived.by(() => {
        const edited = record();
        return edited ? recordKey(resource(), edited) : undefined;
    });
    $effect(() => {
        const place = sharedPlace({ slug, openToAi });
        if (isLocked || !place) return;
        const about = { type: 'form' as const, ...place };
        const edited = key;
        return offerContext({
            type: about.type,
            resource: about.resource,
            key: edited,
            label,
            read: () => {
                const { fields, values } = store.getSnapshot();
                return {
                    ...about,
                    ...(edited === undefined ? {} : { key: edited }),
                    values: sharedFormValues(fields, values),
                };
            },
            suggest: (suggestions) => store.suggest(suggestions),
        });
    });
}
