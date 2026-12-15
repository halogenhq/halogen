import { LUCIDE_VERSION, VERSION, type RecordView } from '@halogenhq/core';
import { http, type HttpClient } from '@inertiajs/core';
import { fireEvent, waitFor } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { CorpusCase } from './case.gen';
import { find, stage } from './harness';
import { hookProblems, missingHooks } from './hooks';
import { layoutProblems } from './layout';
import { isScene, type Mount } from './scene';

type Corpus = { description: string; cases: CorpusCase[] };

// The frozen cases that every backend's builders reproduce, by version and file. The build bundles them, so the
// published package carries the corpus whole.
const corpora = Object.entries(
    import.meta.glob<Corpus>('../../../conformance/corpus/v*/*.json', { eager: true, import: 'default' }),
).map(([path, corpus]) => {
    const [version, file] = path.split('/').slice(-2);
    return { version, file, corpus };
});

export type CorpusOptions = {
    // Renders each case's scene.
    mount: Mount;
    // The release that the renderer pins its framework's lucide package at, which must be `LUCIDE_VERSION`, since every
    // lucide package has the same releases.
    lucide: string;
};

// Registers a Vitest test for each case of every schema version that the package holds, so that a renderer keeps
// rendering schema N-1. A case whose layout steps at anything but a container size, or that leaves a form's columns or
// a table's filters layout to the renderer, fails before it renders.
export function runCorpus({ mount, lucide }: CorpusOptions): void {
    const versions = [...new Set(corpora.map(({ version }) => version))];
    const page = stage(mount);
    let client: HttpClient;
    beforeEach(() => {
        client = http.getClient();
    });
    afterEach(() => http.setClient(client));

    it('holds a corpus of the current schema version', () => {
        expect(versions).toContain(`v${VERSION}`);
    });

    it("pins its lucide package at the release of the schema's icons", () => {
        expect(lucide).toBe(LUCIDE_VERSION);
    });

    for (const { version, file, corpus } of corpora) {
        describe(`${version}/${file}`, () => {
            it.each(corpus.cases.map((testCase) => [testCase.name, testCase] as const))(
                '%s',
                async (_, testCase) => {
                    expect(layoutProblems(testCase)).toEqual([]);
                    http.setClient(serverOf(testCase));
                    await page.show(testCase);
                    for (const click of [testCase.click ?? []].flat()) {
                        const [trigger] = await find(click);
                        fireEvent.click(trigger);
                    }
                    for (const query of testCase.expect) await find(query);
                    await waitFor(() => expect(missingHooks(testCase, document.body)).toEqual([]), { timeout: 5000 });
                    expect(hookProblems(document.body)).toEqual([]);
                    await page.audit();
                },
                20_000,
            );
        });
    }
}

// The server behind a case's page: it answers the View modal of the list's first record, and nothing to another request.
function serverOf(testCase: CorpusCase): HttpClient {
    return {
        async request({ url }) {
            let data = '{}';
            if (isScene(testCase, 'list') && url.endsWith('/record-view')) {
                const view: RecordView = { resource: testCase.resource, record: testCase.records[0], entryUrls: {} };
                data = JSON.stringify(view);
            }
            return { status: 200, data, headers: {} };
        },
    };
}
