import type { SelectOption, Translator } from '@halogenhq/core';

// The choices of a field that writes `true` or `false`.
export const booleanOptions = (t: Translator): SelectOption[] => [
    { value: 'true', label: t('values.true') },
    { value: 'false', label: t('values.false') },
];
