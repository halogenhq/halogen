import { expect, it } from 'vitest';
import type { Filter, FilterValue } from './contract.gen';
import { filteredLanes } from './filtered-lanes';
import { EMPTY_OPTION } from './filters';

const lanes = ['', 'draft', 'ready'].map((key) => ({ key }));
const filters = [{ component: 'SelectFilter', name: 'stage', label: 'Stage' }] as Filter[];
const kept = (values: Record<string, FilterValue>, all = filters) =>
    filteredLanes(lanes, { column: 'stage' }, all, values).map(({ key }) => key);

it("leaves in the lanes that the filter of the lanes' own column keeps", () => {
    expect(kept({ stage: ['draft', EMPTY_OPTION] })).toEqual(['', 'draft']);
    expect(kept({ stage: 'ready' })).toEqual(['ready']);
    expect(kept({ author: '1' })).toEqual(['', 'draft', 'ready']);
    expect(kept({ stage: ['gone'] })).toEqual(['', 'draft', 'ready']);
    expect(kept({ stage: 'ready' }, [])).toEqual(['', 'draft', 'ready']);
});
