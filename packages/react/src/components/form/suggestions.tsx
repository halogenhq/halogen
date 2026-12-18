import {
    colorClass,
    isBuiltin,
    isPresented,
    recordKey,
    type FormField,
    type FormStore,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { offerContext, sharedFormValues } from '@halogenhq/core/assistant-context';
import { useEffect } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { valueChunk } from '@/components/form/form-chunks';
import { Banner } from '@/components/patterns/banner';
import { BrowserSuspense, Suspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { useFormSelector } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

const FieldValue = lazyExport(valueChunk, 'FieldValue');
const AnswerText = lazyExport(() => import('@/components/entries/rich-text'), 'AnswerText');

// The form offers its values to a message, and takes the assistant's suggestions for its record while it shows. A locked
// record's form saves nothing, so it offers nothing.
export function useFormOffer(store: FormStore, resource: Resource, record: ResourceRecord | undefined) {
    const t = useTranslator();
    const label = t('assistant.context.form');
    const slug = resource.slug;
    const key = record ? recordKey(resource, record) : undefined;
    const isLocked = !!resource.form.locked;
    useEffect(() => {
        if (isLocked) return;
        return offerContext({
            type: 'form',
            resource: slug,
            key,
            label,
            read: () => {
                const { fields, values } = store.getSnapshot();
                return {
                    type: 'form',
                    resource: slug,
                    ...(key !== undefined && { key }),
                    values: sharedFormValues(fields, values),
                };
            },
            suggest: (suggestions) => store.suggest(suggestions),
        });
    }, [store, label, slug, key, isLocked]);
}

// What the form waits for the user to accept: Accept all writes every value but where the user edited the field since
// its suggestion came.
export function SuggestionsBanner({ store }: { store: FormStore }) {
    const t = useTranslator();
    const count = useFormSelector(store, (form) => Object.keys(form.suggestions).length);
    if (count === 0) return null;
    return (
        <Banner
            actions={
                <>
                    <Button
                        type="button"
                        size="sm"
                        className={cn('h-control-sm', colorClass('primary', 'solid'))}
                        onClick={() => store.acceptSuggestions()}
                    >
                        {t('forms.suggestions.accept_all')}
                    </Button>
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm', controlSurface)}
                        onClick={() => store.dismissSuggestions()}
                    >
                        {t('forms.suggestions.dismiss_all')}
                    </Button>
                </>
            }
        >
            {t('forms.suggestions.waiting', { count })}
        </Banner>
    );
}

// The value that the assistant suggests for the field, under it, until the user accepts or dismisses it.
export function FieldSuggestion({ store, component, id }: { store: FormStore; component: FormField; id: string }) {
    const t = useTranslator();
    const suggestion = useFormSelector(store, () => store.getField(component.name).suggestion);
    if (!suggestion) return null;
    const { value } = suggestion;
    return (
        <div
            data-halogen-suggestion=""
            id={`${id}-suggestion`}
            className="mt-2 flex flex-col gap-2 rounded-md border border-dashed p-3 text-sm"
        >
            <p className="text-muted-foreground">{t('forms.suggestion.label')}</p>
            <SuggestedValue component={component} value={value} />
            <div className="flex gap-2">
                <Button
                    type="button"
                    size="sm"
                    className={cn('h-control-sm', colorClass('primary', 'solid'))}
                    onClick={() => store.acceptSuggestion(component.name)}
                >
                    {t('forms.suggestion.accept')}
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    className={cn('h-control-sm', controlSurface)}
                    onClick={() => store.dismissSuggestion(component.name)}
                >
                    {t('forms.suggestion.dismiss')}
                </Button>
            </div>
        </div>
    );
}

// The model wrote the value, and a record that it read may have told it what to write, so Markdown and rich text draw as
// its answers do, which loads nothing from another site, rather than as the field's own value.
function SuggestedValue({ component, value }: { component: FormField; value: unknown }) {
    const text = typeof value === 'string' ? value : JSON.stringify(value);
    if (!isBuiltin(component) || !isPresented(component)) return <p>{text}</p>;
    if (component.component === 'MarkdownEditor' || component.component === 'RichEditor') {
        return (
            <BrowserSuspense fallback={null}>
                <AnswerText source={text} />
            </BrowserSuspense>
        );
    }
    return (
        <Suspense fallback={null}>
            <FieldValue component={{ ...component, hiddenLabel: true }} value={value} />
        </Suspense>
    );
}
