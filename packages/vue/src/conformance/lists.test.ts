// @vitest-environment jsdom
import { runList } from '@halogenhq/conformance';
import { mount } from '@/test/mount-scene';

runList({ mount });
