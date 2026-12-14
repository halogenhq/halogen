import { describe, expect, it } from 'vitest';
import type { CorpusCase, Scene } from './case.gen';
import { isScene, sceneKind, type SceneKind } from './scene-kind';

/**
 * A scene of each kind by its keys alone, among them those that two kinds share: a resource, which an action's header,
 * a resource's page and a list hold, a record, which a form, an infolist and a resource's page hold, and the widgets'
 * data, which the widgets and a dashboard's page hold.
 */
const scenes = {
    notification: { toasts: [] },
    menu: { menu: 'user' },
    action: { actions: [], open: 'publish', resource: {}, record: {} },
    resourcePage: { resourcePage: 'index', resource: {}, records: [], headerActions: [] },
    form: { form: {}, operation: 'edit', record: {} },
    infolist: { infolist: {}, record: {} },
    list: { resource: {}, records: [] },
    widgets: { widgets: [], data: {} },
    dashboard: { dashboard: {}, data: {} },
    renderHook: { hook: 'bodyStart', renderHooks: [] },
    customPage: { page: { component: 'Reports', url: '/admin/reports', props: {} } },
} as unknown as Record<SceneKind, Scene>;

const corpora = import.meta.glob<{ cases: CorpusCase[] }>('../../../conformance/corpus/v*/*.json', {
    eager: true,
    import: 'default',
});

describe('sceneKind', () => {
    it.each(Object.entries(scenes) as [SceneKind, Scene][])('tells a %s scene by its keys', (kind, scene) => {
        expect(sceneKind(scene)).toBe(kind);
        expect(isScene(scene, kind)).toBe(true);
    });

    it("tells each case of the corpus as one of the corpus's kinds", () => {
        const kinds = new Set(Object.values(corpora).flatMap(({ cases }) => cases.map(sceneKind)));
        expect([...kinds].sort()).toEqual(['dashboard', 'form', 'infolist', 'list', 'widgets']);
    });
});
