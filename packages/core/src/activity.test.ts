import { describe, expect, it } from 'vitest';
import { activityLabel, actorName } from './activity';
import type { ActivityEntry } from './contract.gen';
import type { Translator } from './i18n';

const t = ((key: string, values: Record<string, unknown> = {}) =>
    [key, ...Object.values(values)].join(' ')) as unknown as Translator;

describe('activityLabel', () => {
    it('counts the other records of a bulk run', () => {
        const entry = { label: 'Publish', batchSize: 3 } as ActivityEntry;
        expect(activityLabel(entry, t)).toBe('activity.with_others Publish 2');
        expect(activityLabel({ ...entry, batchSize: 1 }, t)).toBe('Publish');
        expect(activityLabel({ ...entry, batchSize: undefined }, t)).toBe('Publish');
    });
});

describe('actorName', () => {
    it('names who or what acted as the actor', () => {
        const entry = { actor: { name: 'Minh' } } as ActivityEntry;
        expect(actorName(entry, t)).toBe('Minh');
        expect(actorName({ ...entry, origin: { kind: 'mcp', client: 'Claude' } }, t)).toBe('activity.via Minh Claude');
        expect(actorName({ ...entry, origin: { kind: 'api', client: 'Zapier' } }, t)).toBe('activity.via_api Minh');
        expect(actorName({ ...entry, origin: { kind: 'assistant' } }, t)).toBe('activity.via_assistant Minh');
        const acting = { kind: 'impersonation', impersonator: 'Linh' } as const;
        expect(actorName({ ...entry, origin: acting }, t)).toBe('activity.by Minh Linh');
        expect(actorName({ ...entry, origin: { kind: 'impersonation' } }, t)).toBe('activity.by_someone_else Minh');
        expect(actorName({} as ActivityEntry, t)).toBe('activity.system');
    });
});
