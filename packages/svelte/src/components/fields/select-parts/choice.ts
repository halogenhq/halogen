import type { SelectChoice } from '@halogenhq/core/choices';

export type SingleProps = {
    choice: SelectChoice;
    value: string | null;
    onChange: (key: string | null) => void;
    onBlur?: () => void;
};

export type ListProps = {
    choice: SelectChoice;
    value: string[];
    onChange: (keys: string[]) => void;
    onBlur?: () => void;
};
