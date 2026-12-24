import { formatNumber } from '@halogenhq/core';
import { useFormattingLocale, useIsBelow, useIsWriting, useTranslator } from '@halogenhq/react';

export function ResultCount({ count }: { count: number }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const isSaving = useIsWriting();
    const isPhone = useIsBelow('sm');

    return <p aria-busy={isSaving}>{isPhone ? formatNumber(count, { locale }) : t('controls.results', { count })}</p>;
}
