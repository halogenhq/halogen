<script lang="ts">
    import { formatKilobytes, type FileUpload } from '@halogenhq/core';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    let { component }: { component: FileUpload } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();

    const hints = $derived.by(() => {
        const { maxSize, minFiles, maxFiles, multiple, imageDimensions: bounds, imageAspectRatio: ratio } = component;
        return [
            maxSize != null &&
                t(multiple ? 'forms.fields.file_upload.max_size' : 'forms.fields.file_upload.max_size_one', {
                    size: formatKilobytes(maxSize, locale.current),
                }),
            !!(multiple && minFiles) && t('forms.fields.file_upload.min_files', { count: minFiles }),
            multiple && maxFiles != null && t('forms.fields.file_upload.max_files', { count: maxFiles }),
            ratio && `${ratio.width}:${ratio.height}`,
            bounds?.minWidth != null && t('forms.fields.file_upload.min_width', { pixels: bounds.minWidth }),
            bounds?.maxWidth != null && t('forms.fields.file_upload.max_width', { pixels: bounds.maxWidth }),
            bounds?.minHeight != null && t('forms.fields.file_upload.min_height', { pixels: bounds.minHeight }),
            bounds?.maxHeight != null && t('forms.fields.file_upload.max_height', { pixels: bounds.maxHeight }),
        ]
            .filter((hint): hint is string => !!hint)
            .map((hint, index) =>
                index > 0 ? hint : hint.charAt(0).toLocaleUpperCase(locale.current) + hint.slice(1),
            );
    });
</script>

<p>
    {#each hints as hint, index (hint)}{index > 0 ? ' · ' : ''}<span>{hint}</span>{/each}
</p>
