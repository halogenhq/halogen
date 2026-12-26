// @vitest-environment jsdom
import { runCorpus } from '@halogenhq/conformance';
import pkg from '../../package.json' with { type: 'json' };
import { mount } from '@/test/mount-scene';

runCorpus({ mount, lucide: pkg.dependencies['@lucide/svelte'] });
