// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * The Media library plugin's custom elements against the element contract, hosted as every renderer hosts them, with no
 * renderer. Add a case for each element that the module registers.
 */

runPluginElements({
    load: () => import('../src/example.js'),
    cases: [
        {
            name: 'the notice at the end of the sidebar',
            kind: 'hook',
            component: 'MediaLibraryNotice',
            props: { props: {} },
            expect: [{ text: 'MediaLibrary' }],
        },
    ],
});
