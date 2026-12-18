// @vitest-environment jsdom
import type { Filter } from '@halogenhq/core';
import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { useFilterLabels } from '@/hooks/use-filter-labels';

afterEach(cleanup);

describe('useFilterLabels', () => {
    it("words a ternary's value as a screen's query holds it, JSON's true and false", () => {
        const published = { component: 'TernaryFilter', name: 'published', label: 'Published' } as Filter;
        const { result } = renderHook(() => useFilterLabels([published], { published: 'true' }, '/admin/posts'));
        expect(result.current.published).toEqual({ '1': 'Yes', '0': 'No', true: 'Yes', false: 'No' });
    });
});
