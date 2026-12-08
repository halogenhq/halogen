import { LUCIDE_VERSION, VERSION } from '@halogenhq/core';
import { fireEvent } from '@testing-library/dom';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { find, stage, type Query, type RoleQuery } from './harness';
import { layoutProblems } from './layout';
import type { FormScene, InfolistScene, ListScene, Mount, WidgetsScene } from './scene';

/**
 * A case of the schema corpus (D31): a form, an infolist, a list page or a dashboard's widgets that the builders
 * produced, what to click on it, and what it must then show.
 */
export type CorpusCase = {
    name: string;
    expect: Query[];
    /**
     * What to click before the expectations, the first element each query finds, in turn: an action's trigger, or a
     * row's menu and then its item.
     */
    click?: RoleQuery | RoleQuery[];
} & (FormScene | InfolistScene | ListScene | WidgetsScene);

type Corpus = { description: string; cases: CorpusCase[] };

/** The package's corpus, `corpus/v{N}/*.json`, which `crates/halogen/tests/corpus.rs` generates from the builders. */
const root = join(import.meta.dirname, '../corpus');

export type CorpusOptions = {
    /** The renderer's binding, which renders each case's scene. */
    mount: Mount;
    /**
     * The release that the renderer pins its framework's lucide package at, which must be the one whose icons the
     * schema lists (`LUCIDE_VERSION`), since every lucide package has the same releases.
     */
    lucide: string;
};

/**
 * Registers a Vitest test for each case of the schema corpus of every version that the package holds, so that a
 * renderer keeps rendering schema N-1. Each test mounts the case's scene, clicks what the case clicks with Testing
 * Library's `fireEvent`, and fails when the page doesn't show what the case expects, as a renamed key does, when a
 * component renders as unknown, when anything logs an error, or when axe finds a WCAG 2.2 A or AA violation. A case
 * whose layout steps at anything but a container size, or that leaves a form's columns or a table's filters layout to
 * the renderer, fails before it renders.
 */
export function runCorpus({ mount, lucide }: CorpusOptions): void {
    const versions = readdirSync(root, { withFileTypes: true })
        .filter((entry) => entry.isDirectory() && /^v\d+$/.test(entry.name))
        .map((entry) => entry.name);
    const page = stage(mount);

    it('holds a corpus of the current schema version', () => {
        expect(versions).toContain(`v${VERSION}`);
    });

    it("pins its lucide package at the release of the schema's icons", () => {
        expect(lucide).toBe(LUCIDE_VERSION);
    });

    for (const version of versions) {
        const directory = join(root, version);
        for (const file of readdirSync(directory).filter((name) => name.endsWith('.json'))) {
            const corpus = JSON.parse(readFileSync(join(directory, file), 'utf8')) as Corpus;
            describe(`${version}/${file}`, () => {
                it.each(corpus.cases.map((testCase) => [testCase.name, testCase] as const))(
                    '%s',
                    async (_, testCase) => {
                        expect(layoutProblems(testCase)).toEqual([]);
                        await page.show(testCase);
                        for (const click of [testCase.click ?? []].flat()) {
                            const [trigger] = await find(click);
                            fireEvent.click(trigger);
                        }
                        for (const query of testCase.expect) await find(query);
                        await page.audit();
                    },
                    20_000,
                );
            });
        }
    }
}
